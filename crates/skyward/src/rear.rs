//! The rear-panel status screen of the Xiaomi 18 Pro Max (madrid).
//!
//! The rear panel is a 596 × 976 DSI display. Its content is drawn in
//! landscape (976 × 596) and turned a quarter clockwise for scan-out, as
//! Android's SurfaceFlinger does for it. It has four cards a tap on the rear
//! touchscreen walks round: the clock, the battery, the system and the links.
//! While an install, restore or backup is at work, its progress takes over.

use anyhow::{anyhow, Result};
use skyward_info::DeviceInfo;
use skyward_install::Stage;
use skyward_ui::app::{Install, State};
use skyward_ui::fmt;
use skyward_ui::surface::kms::KmsSurface;
use skyward_ui::{Canvas, Fonts, Rgba, Surface};

/// The landscape canvas handed to the renderer.
const PAGE_W: u32 = 976;
const PAGE_H: u32 = 596;
/// The rear panel's preferred mode, and the size of the frame it scans out.
const SCAN_W: u32 = 596;
const SCAN_H: u32 = 976;

const BACKGROUND: Rgba = Rgba::rgb(2, 6, 7);
const INK: Rgba = Rgba::rgb(239, 246, 247);
const MUTED: Rgba = Rgba::rgb(116, 142, 148);
const MINT: Rgba = Rgba::rgb(112, 235, 204);
const WARM: Rgba = Rgba::rgb(255, 163, 122);
const TRACK: Rgba = Rgba::rgb(29, 43, 45);
const DOT_OFF: Rgba = Rgba::rgb(45, 64, 68);
/// The rear camera overlaps a little of the panel. The page is turned a
/// quarter clockwise into the panel's scan-out frame, so the viewer's left
/// is the page's +x; keep the whole status layout this far past centre.
const CAMERA_CLEARANCE: f32 = 44.0;
/// The centre all the cards keep, clear of the rear camera.
const CX: f32 = PAGE_W as f32 / 2.0 + CAMERA_CLEARANCE;

/// What the rear panel may use now, as the pages keep it.
pub struct RearNow<'a> {
    pub clock: &'a str,
    pub info: &'a DeviceInfo,
    pub state: &'a State,
    pub sideloading: bool,
}

/// A running install, backup or restore: a title, the step it is on, and how
/// far through that step, when the step can say.
struct Progress {
    title: String,
    detail: String,
    share: Option<f32>,
}

/// The rear panel of a madrid, opened beside the front screen.
pub struct Rear {
    panel: KmsSurface,
    /// The contents last drawn: the clock, the readings and the card, so the
    /// page is only redrawn when one of them changes.
    shown: Option<String>,
    /// 0 clock, 1 battery, 2 system, 3 links. The progress page is automatic.
    page: usize,
    /// Whether the rear digitizer has been put back into its double-tap gesture
    /// mode for this lit stretch. That is how its taps reach us.
    gesture_armed: bool,
}

impl Rear {
    /// Open the second built-in panel from the card the front screen already
    /// holds. It must be the 596 × 976 rear panel; anything else is refused.
    pub fn open(front: &KmsSurface) -> Result<Self> {
        let panel = front.open_secondary(1)?;
        let (w, h) = panel.size();
        if (w, h) != (SCAN_W, SCAN_H) {
            return Err(anyhow!("the second panel is {w}x{h}, expected the {SCAN_W}x{SCAN_H} madrid rear display"));
        }
        Ok(Self { panel, shown: None, page: 0, gesture_armed: false })
    }

    /// A tap on the rear touchscreen walks to the next card: clock → battery →
    /// system → links. The progress card joins on its own while work is busy.
    pub fn tap(&mut self) {
        self.page = (self.page + 1) % 4;
        self.shown = None;
    }

    /// Bring the rear status page up to date. When the front panel is not lit
    /// the rear panel is turned off, and it comes back with its last card
    /// replaced by the current readings.
    pub fn update(&mut self, front: &mut KmsSurface, awake: bool, now: &RearNow<'_>, fonts: &Fonts) -> Result<()> {
        if !awake {
            self.gesture_armed = false;
            if !self.panel.is_off() {
                self.panel.turn_off()?;
                self.shown = None;
            }
            return Ok(());
        }
        if now.clock.is_empty() {
            // The first tick has not set the clock yet; leave the panel dark.
            return Ok(());
        }
        // The rear digitizer wakes in normal touch mode, but the driver does
        // not deliver its coordinates in recovery; what it does deliver is
        // KEY_WAKEUP for a double tap. Put touch id 1 back into that gesture
        // mode on every lit stretch, and leave the display lit. A rear tap
        // then arrives as Event::RearWake and walks to the next card.
        if !self.gesture_armed {
            match arm_rear_gesture() {
                Ok(()) => { let _ = skyward_sys::kmsg("madrid rear touch: double-tap gesture armed"); }
                Err(e) => { let _ = skyward_sys::kmsg(&format!("madrid rear touch: gesture arm failed: {e:#}")); }
            }
            self.gesture_armed = true;
        }
        let progress = active_progress(now);
        let page = if progress.is_some() { 4 } else { self.page };
        let key = fingerprint(now, page, progress.as_ref());
        if self.shown.as_deref() == Some(key.as_str()) {
            return Ok(());
        }

        // Both panels share one DRM file. The front's page flip travels on the
        // same event queue, so wait for it before the silent rear commit.
        front.settle()?;
        let image = draw(fonts, self.page, now, progress.as_ref());
        let mut scan = Canvas::new(SCAN_W, SCAN_H);
        rotate_clockwise(&image.data, &mut scan.data, PAGE_W, PAGE_H);
        self.panel.present(&scan)?;
        self.shown = Some(key);
        Ok(())
    }
}


/// Select touch id 1 (the rear panel) on a freshly opened xiaomi-touch file
/// and send one SET_CUR_VALUE in the 1032-byte common-data form.
fn rear_touch_set(file: &std::fs::File, mode: u16, value: i32) -> Result<()> {
    use std::os::fd::AsRawFd;
    let fd = file.as_raw_fd();
    // Touch id selection is per open file; it is the command-3 ioctl and
    // takes the id by value. Then SET_CUR_VALUE is command 0 with the size
    // of the common-data block coded into the request: 0x408 << 16 | 0x5400.
    let rc = unsafe { libc::ioctl(fd, 0x5403 as libc::c_int, 1usize) };
    if rc < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let mut msg = [0u8; 1032];
    msg[0] = 1; // touch id 1, the rear panel
    msg[1] = 0; // SET_CUR_VALUE
    msg[2..4].copy_from_slice(&mode.to_le_bytes());
    msg[4..8].copy_from_slice(&1u32.to_le_bytes());
    msg[8..12].copy_from_slice(&value.to_le_bytes());
    let rc = unsafe { libc::ioctl(fd, 0x0408_5400 as libc::c_int, msg.as_mut_ptr()) };
    if rc < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

/// Put the rear digitizer into the double-tap gesture mode that reports
/// KEY_WAKEUP while the display stays lit: Touch_Doubletap_Mode (14) = 1 and
/// Touch_Power_Status (19) = 0. The power-status call makes the goodix
/// driver suspend the chip into gesture scanning.
fn arm_rear_gesture() -> Result<()> {
    let file = std::fs::OpenOptions::new().read(true).write(true).open("/dev/xiaomi-touch")?;
    rear_touch_set(&file, 14, 1)?;
    rear_touch_set(&file, 19, 0)?;
    Ok(())
}

impl Drop for Rear {
    fn drop(&mut self) {
        if let Err(e) = self.panel.turn_off() {
            eprintln!("rear display: power down failed: {e:#}");
        }
    }
}

/// A changeable form of everything the rear cards show, so the panel only
/// redraws when one of them has changed.
fn fingerprint(now: &RearNow<'_>, page: usize, progress: Option<&Progress>) -> String {
    let mut key = format!("{page}|{}", now.clock);
    if let Some(b) = &now.info.battery {
        key += &format!("|{}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}", b.level, b.charging(), b.temp, b.cycles, b.voltage, b.full, b.design, b.health);
    } else {
        key += "|--";
    }
    key += &format!(
        "|{:?}|{:?}|{:?}|{:?}|{}|{}",
        now.info.os_version,
        now.info.android,
        now.info.security_patch,
        now.info.kernel,
        now.info.slot.map(|s| s.letter()).unwrap_or("-"),
        now.info.boot.unlocked.map(|v| v as u8).unwrap_or(2),
    );
    key += &format!(
        "|{}|{}|{}|{}|{}|{}|{}",
        fmt::data(now.state.lang, &now.state.data),
        now.state.wlan_on,
        now.state.file_transfer,
        now.state.file_serve,
        now.state.file_serve_url.as_deref().unwrap_or(""),
        now.state.adb,
        now.sideloading,
    );
    if let Some(p) = progress {
        key += &format!("|{}|{}|{:?}", p.title, p.detail, p.share);
    }
    key
}

fn share_of(done: u64, total: u64) -> Option<f32> {
    if total == 0 {
        None
    } else {
        Some((done as f64 / total as f64).clamp(0.0, 1.0) as f32)
    }
}

fn percent(share: f32) -> u32 {
    (share.clamp(0.0, 1.0) * 100.0).floor() as u32
}

/// The words for a stage of an install or a restore, and how far through it.
fn stage_progress(stage: &Stage) -> (String, Option<f32>) {
    match stage {
        Stage::Writing { done, total } => {
            let s = share_of(*done, *total);
            let text = match s {
                Some(s) => format!("正在写入系统  {}%", percent(s)),
                None => "正在写入系统…".to_string(),
            };
            (text, s)
        }
        Stage::Verifying { index, count, partition } => {
            let s = if *count == 0 { None } else { Some((*index as f32 / *count as f32).clamp(0.0, 1.0)) };
            (format!("正在校验 {partition}  {}/{}", index + 1, count), s)
        }
        Stage::Finishing => ("正在完成更新…".to_string(), None),
        Stage::Resizing => ("正在调整分区…".to_string(), None),
        Stage::Flashing { done, total } => {
            let s = share_of(*done, *total);
            let text = match s {
                Some(s) => format!("正在写入分区  {}%", percent(s)),
                None => "正在写入分区…".to_string(),
            };
            (text, s)
        }
        Stage::Script { thousandths } => {
            let s = (*thousandths as f32 / 1000.0).clamp(0.0, 1.0);
            (format!("正在运行安装脚本  {}%", *thousandths / 10), Some(s))
        }
        Stage::Signature { done, total } => {
            let s = share_of(*done, *total);
            let text = match s {
                Some(s) => format!("正在验证签名  {}%", percent(s)),
                None => "正在验证签名…".to_string(),
            };
            (text, s)
        }
        Stage::Reflashing { done, total } => {
            let s = share_of(*done, *total);
            let text = match s {
                Some(s) => format!("正在写回 Skyward  {}%", percent(s)),
                None => "正在写回 Skyward…".to_string(),
            };
            (text, s)
        }
        Stage::Allocating { done, total } => {
            let s = share_of(*done, *total);
            let text = match s {
                Some(s) => format!("正在分配空间  {}%", percent(s)),
                None => "正在分配空间…".to_string(),
            };
            (text, s)
        }
        Stage::Root { done, total } => {
            let s = share_of(*done, *total);
            let text = match s {
                Some(s) => format!("正在处理 Root  {}%", percent(s)),
                None => "正在处理 Root…".to_string(),
            };
            (text, s)
        }
        Stage::Storing => ("正在保存启动项…".to_string(), None),
    }
}

fn simple(title: &str, detail: &str) -> Progress {
    Progress { title: title.to_string(), detail: detail.to_string(), share: None }
}

/// What an install at work is doing; none while it is idle, waiting for a
/// choice, or already finished.
fn install_progress(install: &Install) -> Option<Progress> {
    match install {
        Install::Idle | Install::Finished { .. } | Install::Wiped(_) => None,
        Install::Starting => Some(simple("正在安装", "正在准备安装…")),
        Install::Opening => Some(simple("正在安装", "正在打开安装包…")),
        Install::Locked(_) => Some(simple("正在安装", "等待解锁设备…")),
        Install::Waiting => Some(simple("正在安装", "等待电脑发送安装包…")),
        Install::Checking { stage, .. } => Some(match stage {
            Some(stage) => {
                let (detail, share) = stage_progress(stage);
                Progress { title: "正在校验安装包".to_string(), detail, share }
            }
            None => simple("正在校验安装包", "正在检查安装包…"),
        }),
        Install::Choosing(_) => Some(simple("正在安装", "等待选择写入位置…")),
        Install::Confirming { .. } => Some(simple("正在安装", "等待确认…")),
        Install::Updating { stage, .. } => Some(match stage {
            Some(stage) => {
                let (detail, share) = stage_progress(stage);
                Progress { title: "正在安装".to_string(), detail, share }
            }
            None => simple("正在安装", "正在准备更新…"),
        }),
        Install::Flashing { partition, stage } => Some(match stage {
            Some(stage) => {
                let (detail, share) = stage_progress(stage);
                Progress { title: format!("正在刷入 {partition}"), detail, share }
            }
            None => simple(&format!("正在刷入 {partition}"), "正在写入分区…"),
        }),
        Install::ConfirmingScript => Some(simple("正在安装", "等待确认安装脚本…")),
        Install::SystemChoosing(_) => Some(simple("正在安装系统", "等待选择安装空间…")),
        Install::Systeming { name, stage } => Some(match stage {
            Some(stage) => {
                let (detail, share) = stage_progress(stage);
                Progress { title: format!("正在安装 {name}"), detail, share }
            }
            None => simple(&format!("正在安装 {name}"), "正在准备系统…"),
        }),
        Install::Scripting { stage, running } => Some(match stage {
            Some(stage) => {
                let (detail, share) = stage_progress(stage);
                Progress { title: "正在运行安装脚本".to_string(), detail, share }
            }
            None if *running => simple("正在运行安装脚本", "脚本正在运行…"),
            None => simple("正在运行安装脚本", "正在准备脚本…"),
        }),
        Install::Wiping => Some(simple("正在清除数据", "正在清除全部用户数据…")),
        Install::Ending => Some(simple("正在收尾", "正在结束安装…")),
    }
}

fn active_progress(now: &RearNow<'_>) -> Option<Progress> {
    if let Some(p) = install_progress(&now.state.install) {
        return Some(p);
    }
    let job = now.state.backup_job.as_ref()?;
    if job.outcome.is_some() {
        return None;
    }
    let title = if job.restore { "正在恢复备份" } else { "正在备份" };
    let (detail, share) = match &job.at {
        Some(at) => {
            let item = job.plan.get(at.item).map(|(name, _)| name.as_str()).unwrap_or("…");
            let verb = if at.checking { "正在校验" } else if job.restore { "正在读取" } else { "正在写入" };
            (format!("{verb} {item}"), share_of(at.done, at.of))
        }
        None => ("正在准备…".to_string(), None),
    };
    Some(Progress { title: title.to_string(), detail, share })
}

fn dots(page: &mut Canvas, active: usize) {
    for i in 0..4usize {
        let x = CX + (i as f32 - 1.5) * 22.0;
        if i == active {
            page.fill_round_rect(x - 9.0, 550.0, 18.0, 6.0, 3.0, MINT);
        } else {
            page.fill_circle(x, 553.0, 3.0, DOT_OFF);
        }
    }
}

fn heading(page: &mut Canvas, fonts: &Fonts, text: &str) {
    page.text_center(&fonts.heading, text, CX, 55.0, 36.0, INK);
    page.fill_round_rect(CX - 22.0, 79.0, 44.0, 4.0, 2.0, MINT);
}

fn draw_clock(page: &mut Canvas, fonts: &Fonts, now: &RearNow<'_>) {
    page.text_center(&fonts.heading, "Skyward", CX, 88.0, 34.0, MUTED);
    page.fill_round_rect(CX - 42.0, 122.0, 84.0, 4.0, 2.0, MINT);
    page.text_center(&fonts.display, now.clock, CX, 272.0, 198.0, INK);

    let bar_w = 300.0;
    let bar_x = CX - bar_w / 2.0;
    let bar_y = 492.0;
    let bar_h = 12.0;
    if let Some(b) = &now.info.battery {
        let level = b.level.min(100);
        let charging = b.charging();
        let low = level < 15 && !charging;
        let tone = if low {
            WARM
        } else if charging {
            MINT
        } else {
            INK
        };
        let label = if charging { format!("+ {level}%") } else { format!("{level}%") };
        page.text_center(&fonts.strong, &label, CX, 432.0, 54.0, tone);
        page.fill_round_rect(bar_x, bar_y, bar_w, bar_h, 6.0, TRACK);
        let filled = (bar_w * level as f32 / 100.0).clamp(0.0, bar_w);
        if filled > 0.0 {
            page.fill_round_rect(bar_x, bar_y, filled, bar_h, 6.0f32.min(filled / 2.0), tone);
        }
    } else {
        page.text_center(&fonts.strong, "--%", CX, 432.0, 54.0, MUTED);
        page.fill_round_rect(bar_x, bar_y, bar_w, bar_h, 6.0, TRACK);
    }
}

fn draw_battery(page: &mut Canvas, fonts: &Fonts, now: &RearNow<'_>) {
    heading(page, fonts, "电池");
    let lang = now.state.lang;
    let Some(b) = &now.info.battery else {
        page.text_center(&fonts.display, "--", CX, 200.0, 140.0, MUTED);
        page.text_center(&fonts.body, "暂无电量读数", CX, 300.0, 30.0, MUTED);
        return;
    };
    let level = b.level.min(100);
    let charging = b.charging();
    let tone = if charging { MINT } else if level < 15 { WARM } else { INK };
    page.text_center(&fonts.display, &format!("{level}%"), CX, 160.0, 138.0, INK);
    page.text_center(&fonts.strong, fmt::charge(lang, b.charge), CX, 252.0, 29.0, tone);

    let bar_w = 380.0;
    page.fill_round_rect(CX - bar_w / 2.0, 292.0, bar_w, 10.0, 5.0, TRACK);
    let filled = (bar_w * level as f32 / 100.0).clamp(0.0, bar_w);
    if filled > 0.0 {
        page.fill_round_rect(CX - bar_w / 2.0, 292.0, filled, 10.0, 5.0f32.min(filled / 2.0), tone);
    }

    let health = match (b.full, b.design) {
        (Some(full), Some(design)) if design > 0 => Some(format!("{}%", (full * 100 + design / 2) / design)),
        _ => None,
    };
    let cycles = b.cycles.map(|n| format!("{n} 次"));
    let temp = b.temp.map(fmt::celsius);
    let volts = b.voltage.map(fmt::volts);
    let metrics: [(&str, String); 4] = [
        ("健康", health.unwrap_or_else(|| "—".to_string())),
        ("循环", cycles.unwrap_or_else(|| "—".to_string())),
        ("温度", temp.unwrap_or_else(|| "—".to_string())),
        ("电压", volts.unwrap_or_else(|| "—".to_string())),
    ];
    for (i, (label, value)) in metrics.iter().enumerate() {
        let x = CX + (i as f32 - 1.5) * 170.0;
        page.text_center(&fonts.heading, label, x, 372.0, 23.0, MUTED);
        page.text_center_in(&fonts.strong, value, x, 416.0, 32.0, INK, 160.0);
    }
}

fn draw_system(page: &mut Canvas, fonts: &Fonts, now: &RearNow<'_>) {
    heading(page, fonts, "系统");
    let i = now.info;
    let l = now.state.lang;
    page.text_center_in(&fonts.strong, i.os_version.as_deref().unwrap_or("—"), CX, 144.0, 46.0, INK, 820.0);
    let mut parts = Vec::new();
    if let Some(android) = &i.android {
        parts.push(format!("Android {android}"));
    }
    if let Some(p) = &i.security_patch {
        parts.push(format!("安全补丁 {:04}-{:02}-{:02}", p.year, p.month, p.day));
    }
    page.text_center_in(&fonts.body, &parts.join(" · "), CX, 198.0, 27.0, MUTED, 820.0);
    page.fill_rect(CX - 260.0, 231.0, 520.0, 2.0, TRACK);

    let slot = i.slot.map(|s| s.letter().to_string()).unwrap_or_else(|| "—".to_string());
    let data = fmt::data(l, &now.state.data).to_string();
    let boot = match i.boot.unlocked {
        Some(true) => "已解锁".to_string(),
        Some(false) => "已锁定".to_string(),
        None => "—".to_string(),
    };
    let cols = [("槽位", slot), ("数据", data), ("Bootloader", boot)];
    for (k, (label, value)) in cols.iter().enumerate() {
        let x = CX + (k as f32 - 1.0) * 240.0;
        page.text_center(&fonts.heading, label, x, 280.0, 23.0, MUTED);
        page.text_center_in(&fonts.strong, value, x, 325.0, 32.0, if k == 0 { MINT } else { INK }, 224.0);
    }
    if let Some(kernel) = &i.kernel {
        let short = kernel.split('-').next().unwrap_or(kernel);
        page.text_center(&fonts.body, &format!("内核 {short}"), CX, 410.0, 28.0, MUTED);
    }
}

fn draw_link(page: &mut Canvas, fonts: &Fonts, now: &RearNow<'_>) {
    heading(page, fonts, "连接");
    let s = now.state;
    page.text_center(&fonts.heading, "无线传文件", CX, 116.0, 26.0, MUTED);
    if s.file_serve {
        let url = s.file_serve_url.as_deref().unwrap_or("正在启动…");
        page.text_center_in(&fonts.strong, url, CX, 167.0, 37.0, MINT, 840.0);
    } else {
        page.text_center(&fonts.heading, "未开启", CX, 167.0, 36.0, MUTED);
    }
    page.fill_rect(CX - 260.0, 219.0, 520.0, 2.0, TRACK);

    let cols = [("USB 传输", s.file_transfer), ("ADB", s.adb), ("WLAN", s.wlan_on)];
    for (k, (label, on)) in cols.iter().enumerate() {
        let x = CX + (k as f32 - 1.0) * 225.0;
        page.text_center(&fonts.heading, label, x, 268.0, 23.0, MUTED);
        page.text_center(&fonts.strong, if *on { "开启" } else { "关闭" }, x, 312.0, 32.0, if *on { MINT } else { MUTED });
    }
    if now.sideloading {
        page.text_center(&fonts.heading, "等待电脑发送安装包", CX, 397.0, 30.0, WARM);
        page.text_center(&fonts.body, "adb sideload", CX, 438.0, 25.0, MUTED);
    } else {
        page.text_center(&fonts.body, "ADB sideload 未在等待", CX, 404.0, 26.0, MUTED);
    }
}

fn draw_progress(page: &mut Canvas, fonts: &Fonts, p: &Progress) {
    heading(page, fonts, "进度");
    page.text_center_in(&fonts.heading, &p.title, CX, 143.0, 56.0, INK, 840.0);
    page.text_center_in(&fonts.body, &p.detail, CX, 207.0, 29.0, MUTED, 840.0);
    if let Some(share) = p.share {
        let share = share.clamp(0.0, 1.0);
        page.text_center(&fonts.display, &format!("{}%", (share * 100.0).round() as u32), CX, 315.0, 142.0, INK);
        let bar_w = 520.0;
        let bar_x = CX - bar_w / 2.0;
        let bar_y = 416.0;
        let bar_h = 12.0;
        page.fill_round_rect(bar_x, bar_y, bar_w, bar_h, 6.0, TRACK);
        if share > 0.0 {
            let filled = bar_w * share;
            page.fill_round_rect(bar_x, bar_y, filled, bar_h, 6.0f32.min(filled / 2.0), MINT);
        }
    } else {
        page.text_center(&fonts.strong, "请稍候…", CX, 315.0, 56.0, MUTED);
    }
    page.text_center(&fonts.heading, "请勿断电，等待完成", CX, 520.0, 28.0, WARM);
}

/// Draw the rear status page in landscape.
fn draw(fonts: &Fonts, page_no: usize, now: &RearNow<'_>, progress: Option<&Progress>) -> Canvas {
    let mut page = Canvas::new(PAGE_W, PAGE_H);
    page.clear(BACKGROUND);
    if let Some(p) = progress {
        draw_progress(&mut page, fonts, p);
        return page;
    }
    match page_no {
        0 => draw_clock(&mut page, fonts, now),
        1 => draw_battery(&mut page, fonts, now),
        2 => draw_system(&mut page, fonts, now),
        _ => draw_link(&mut page, fonts, now),
    }
    dots(&mut page, page_no);
    page
}

/// Turn `src` (a `width × height` RGBA page) a quarter clockwise into the
/// `height × width` scan-out frame the rear panel expects.
fn rotate_clockwise(src: &[u8], dst: &mut [u8], width: u32, height: u32) {
    let (w, h) = (width as usize, height as usize);
    for y in 0..h {
        for x in 0..w {
            let from = (y * w + x) * 4;
            let (to_x, to_y) = (h - 1 - y, x);
            let to = (to_y * h + to_x) * 4;
            dst[to..to + 4].copy_from_slice(&src[from..from + 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clockwise_turns_a_page_into_a_tall_frame() {
        // A 3 × 2 page becomes a 2 × 3 frame: top-left goes to the top-right.
        let src: Vec<u8> = (0..6u8).map(|i| i + 10).collect();
        let mut dst = vec![0u8; 6];
        rotate_clockwise(&src, &mut dst, 3, 2);
        assert_eq!(dst, vec![13, 10, 14, 11, 15, 12]);
    }
}

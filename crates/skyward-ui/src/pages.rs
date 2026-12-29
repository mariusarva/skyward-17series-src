use crate::app::{
    Action, AutoRoot, BackupAt, BackupEnd, BackupField, BackupJob, Check, ClashChoice, Confirm, Damage, Data, Dock, DownloadEnd, EraseStop, Field, FileKind,
    FileOp, FileTask, Folder, Fold, Frame, FsAction, FsChoice, FsRow, Have, HeroArt, Hit, Install, JobEnd, Keep, KernelSuEnd, Keys, LeftOut, LeftOutWhy, Log,
    Menu, Missing, Part, Pick, Place, QuickTool, Region, Rows,
    Screen, SkywardCheck, SkywardEnd, SkywardJob, SkywardStage, Slider, Source, State, Switch, SystemsWork, Target, UsbDrive, UsbLink, Wipe,
    ADDABLE, AOD_DATES, BACKUP_PARTS, DATA_PART, DATA_PARTITION, DOWNLOADS, FASTBOOT_CHOICES, LOGS, MEDIA_PART, SCREEN_OFF, SORT_KEYS, TARGETS, TIME_ZONES,
    UTC, WIPES, installs, listed, slider_place, starting,
};
use crate::canvas::Canvas;
use crate::color::{mix, Rgba};
use crate::editor::{self, EditAct, EditPart, Under};
use crate::files;
use crate::fmt::{self, Verb};
use crate::font::Fonts;
use crate::geom::Rect;
use crate::lang::{same, Lang, Text};
use crate::search;
use crate::term::{self, Term};
use crate::texts;
use crate::theme::Theme;
use crate::icons::{self, Icon};
use crate::widgets::{self, Caption, Detail, DockButton, Fact, Outline, Row, SystemCard, SystemMark, Tone, Trail};
use skyward_info::{DeviceInfo, VERSION};
use skyward_install::{Outcome, Place as FlashPlace, Reflash, Refusal, Stage};
use skyward_net::download::Progress;
use skyward_net::saved::Saved;
use skyward_net::supplicant::Security;
use skyward_net::wlan::{Bands, Network, Power, Stage as Joining};
use skyward_systems::{Held, Other, Who};
use skyward_vab::{Slot, Standing};
use std::borrow::Cow;
use std::path::Path;

// The colours the stock Settings fills its icons' tiles with, the same in
// light and dark mode.
const BLUE: Rgba = Rgba::rgb(0x34, 0x82, 0xff);
const GREEN: Rgba = Rgba::rgb(0x1d, 0xcd, 0x3a);
const PURPLE: Rgba = Rgba::rgb(0x77, 0x67, 0xf9);
const SLATE: Rgba = Rgba::rgb(0x8c, 0x9d, 0xb0);
const ORANGE: Rgba = Rgba::rgb(0xff, 0x69, 0x00);
const RED: Rgba = Rgba::rgb(0xfa, 0x38, 0x2e);

/// What every page draws from: style, typefaces, the device readings, and
/// what the pages hold, from the choices made on them to where the data
/// partition stands.
pub struct Ctx<'a> {
    pub t: &'a Theme,
    pub f: &'a Fonts,
    pub info: &'a DeviceInfo,
    pub state: &'a State,
    /// The shell the terminal page shows, once one has started.
    pub term: Option<&'a Term>,
    /// The part of the page to draw; all of it if none is given. The page
    /// is laid out whole either way.
    pub band: Option<Band>,
}

/// Rows `rows` of a page, and of them the columns `cols`, each from the
/// first to one past the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub rows: (u32, u32),
    pub cols: (u32, u32),
}

pub fn render(screen: Screen, cx: &Ctx) -> Frame {
    match screen {
        Screen::Decrypt => decrypt(cx),
        Screen::Home => home(cx),
        Screen::Settings => settings(cx),
        Screen::Reboot => reboot(cx),
        Screen::Wipe => wipe(cx),
        Screen::FactoryReset => reset(cx),
        Screen::Mount => mount(cx),
        Screen::Install => install(cx),
        Screen::Choose(place) => choose(cx, place),
        Screen::ChooseKo(place) => choose_ko(cx, place),
        Screen::Modules => modules(cx),
        Screen::DataApps => data_apps(cx),
        Screen::DataAppInfo => data_app_info(cx),
        Screen::ModuleInfo => module_info(cx),
        Screen::Installing => installing(cx),
        Screen::About => about(cx),
        Screen::Specs => specs(cx),
        Screen::Charge => charge(cx),
        Screen::ScreenOff => screen_off(cx),
        Screen::Search => search(cx),
        Screen::FileSearch => file_search(cx),
        Screen::Backup => backup(cx),
        Screen::Restore => restore(cx),
        Screen::RestoreBackup => restore_backup(cx),
        Screen::BackupName => backup_name(cx),
        Screen::BackupJob => backup_job(cx),
        Screen::Advanced => advanced(cx),
        Screen::Files => files(cx),
        Screen::FileInfo => file_info(cx),
        Screen::Permissions => permissions(cx),
        Screen::Editor => editor(cx),
        Screen::Unsaved => unsaved(cx),
        Screen::Terminal => terminal(cx),
        Screen::Relabel => relabel(cx),
        Screen::Filesystems => filesystems(cx),
        Screen::Filesystem => filesystem(cx),
        Screen::PartWork => part_work(cx),
        Screen::Language => language(cx),
        Screen::TimeZone => time_zone(cx),
        Screen::TimeZones(region) => time_zones(cx, region),
        Screen::TimeFormat => time_format(cx),
        Screen::AodDate => aod_date_page(cx),
        Screen::FileSort => file_sort_page(cx),
        Screen::Avb => avb_page(cx),
        Screen::Root => root(cx),
        Screen::KernelSu => kernel_su(cx),
        Screen::KernelSuKmi => kernel_su_kmi(cx),
        Screen::KernelSuModule => kernel_su_module(cx),
        Screen::Magisk => magisk(cx),
        Screen::Output => output(cx),
        Screen::Logs => logs(cx),
        Screen::Update => update(cx),
        Screen::SkywardUpdate => skyward_update(cx),
        Screen::License => license(cx),
        Screen::FontLicense => font_license(cx),
        Screen::Slot => slot(cx),
        Screen::Systems => systems(cx),
        Screen::Theme => theme(cx),
        Screen::QuickTools => quick_tools_page(cx),
  Screen::Wallpaper => wallpaper(cx),
        Screen::Fastboot => fastboot(cx),
        Screen::Erase => erase(cx),
        Screen::CantStart => cant_start(cx),
        Screen::Unhandled => unhandled(cx),
        Screen::Rename => rename(cx),
        Screen::Places => places(cx),
        Screen::NewFolder => new_folder(cx),
        Screen::NewFile => new_file(cx),
        Screen::Clash => clash(cx),
        Screen::FileJob => file_job(cx),
        Screen::DeleteEntries => delete_entries(cx),
        Screen::Wlan => wlan(cx),
        Screen::WlanPassword => wlan_password(cx),
        Screen::WlanNetwork => wlan_network(cx),
        Screen::WlanAdd => wlan_add(cx),
    }
}

/// Label and colour of each swipe-to-confirm control: the filesystem
/// page's as `s` says what it is to do.
pub fn confirm_label(which: Confirm, s: &State) -> (&'static str, bool) {
    use texts::confirm;
    let (label, danger) = match which {
        Confirm::Filesystem => match s.fs_action {
            FsAction::Repair => (confirm::REPAIR, true),
            FsAction::Remake(_) => (confirm::CHANGE, true),
        },
        Confirm::Reboot => (confirm::REBOOT, false),
        Confirm::Edl => (confirm::ENTER_EDL, true),
        Confirm::Wipe => (confirm::WIPE, true),
        Confirm::Flash => (confirm::FLASH, true),
        Confirm::Backup => (confirm::BACK_UP, false),
        Confirm::Restore => (confirm::RESTORE, true),
        Confirm::Slot => (confirm::SWITCH, true),
        Confirm::FactoryReset => {
            let label = match s.reset_keep {
                None => confirm::FACTORY_RESET,
                Some(Keep::Storage) => confirm::RESET_KEEPING_STORAGE,
                Some(Keep::Backups) => confirm::RESET_KEEPING_BACKUPS,
                Some(Keep::Nothing) => confirm::RESET_ALL,
            };
            (label, true)
        }
        Confirm::DeleteEntry | Confirm::DeleteEntries | Confirm::DeleteBackup => (confirm::DELETE, true),
        Confirm::Install => (confirm::INSTALL, false),
        Confirm::InstallWipe => (confirm::INSTALL_AND_WIPE, true),
        Confirm::RunScript => (confirm::INSTALL, true),
        Confirm::Merge => (confirm::MERGE, true),
        Confirm::Relabel => (confirm::FIX, true),
        Confirm::Avb => (texts::local::AVB_WRITE, true),
        Confirm::KernelSu => (texts::kernel_su::INSTALL, true),
        Confirm::Magisk => (texts::magisk::INSTALL, true),
        Confirm::SwitchSystem => (confirm::SWITCH_AND_REBOOT, false),
        Confirm::RemoveSystem => (confirm::REMOVE, true),
        Confirm::InstallSystem => (confirm::INSTALL, false),
        Confirm::KeepLock => (confirm::KEEP_LOCK, true),
        Confirm::DataAppRemove => (confirm::DELETE, true),
    };
    (s.lang.pick(label), danger)
}

/// The home page's large title.
pub const HOME_TITLE: &str = "Skyward";

/// The author credited on the upstream About page.
const AUTHOR: &str = "© 2026 Kirk Lin";

/// Where the phone can restart to, and what is said under the name of one
/// that wants it.
const REBOOT_TARGETS: [(Text, Option<Text>); 6] = [
    (texts::reboot::target::SYSTEM, None),
    (texts::reboot::target::RECOVERY, None),
    (same("Fastboot"), Some(texts::reboot::target::FASTBOOT_NOTE)),
    (same("Bootloader"), None),
    (same("EDL"), Some(texts::reboot::target::EDL_NOTE)),
    (texts::reboot::target::POWER_OFF, None),
];

/// A canvas for a page `h` tall in the colour `bg`, holding the rows `cx`
/// asks to be drawn.
fn sheet(cx: &Ctx, h: u32, bg: Rgba) -> Canvas {
    let w = cx.t.m.w;
    let Band { rows, cols } = cx.band.unwrap_or(Band { rows: (0, h), cols: (0, w) });
    Canvas::band(w, h, rows.0..rows.1, cols.0..cols.1, bg)
}

fn page(cx: &Ctx) -> Canvas {
    sheet(cx, cx.t.m.h, cx.t.pal.bg)
}

/// A canvas tall enough for a scrolling page; [`fit`] trims it to the content.
fn long_page(cx: &Ctx) -> Canvas {
    sheet(cx, cx.t.m.h * 3, cx.t.pal.bg)
}

/// How tall a long page whose content ends at `bottom` is: to the bottom
/// margin after it, and never shorter than one screen.
fn fitted(t: &Theme, bottom: f32) -> u32 {
    ((bottom + t.m.bottom_margin).ceil() as u32).max(t.m.h)
}

/// Trim a long page to its content plus the bottom margin, and never shorter
/// than one screen.
fn fit(c: Canvas, t: &Theme, bottom: f32) -> Canvas {
    c.crop_height(fitted(t, bottom))
}

fn hits(rects: &[Rect], actions: &[Action]) -> Vec<Hit> {
    rects.iter().zip(actions).map(|(&rect, &action)| Hit { rect, action }).collect()
}

/// Recovery home, laid out like the Settings root: title, search, a device
/// card, then grouped entries. The status bar carries the readings: the
/// slot, the data partition's lock and the battery's temperature.
/// The phone card at the top of home: the model, the build it runs, the
/// battery and the room the data partition has left, with its bar.
fn home_card(cx: &Ctx, c: &mut Canvas, top: f32, sub: &str) -> f32 {
    let (t, i, l) = (cx.t, cx.info, cx.state.lang);
    let m = &t.m;
    let f = &cx.f;
    let (x, inner) = (m.margin, m.inner);
    let w = m.w as f32 - m.margin * 2.0;
    let h = m.dp(134.0);
    c.fill_round_rect(x, top, w, h, m.card_radius, t.pal.card);
    c.text_top(&f.title, &i.model, x + inner, top + m.dp(18.0), m.dp(19.0), t.pal.text, Some(w - inner * 2.0 - m.dp(92.0)));
    let version = format!("Skyward {VERSION}");
    let vw = c.text_width(&f.body, &version, m.sub_px);
    c.text_top(&f.body, &version, x + w - inner - vw, top + m.dp(24.0), m.sub_px, t.pal.subtitle, None);
    c.text_top(&f.body, sub, x + inner, top + m.dp(46.0), m.sub_px, t.pal.subtitle, Some(w - inner * 2.0));

    let mut y = top + m.dp(74.0);
    if let Some(b) = &i.battery {
        let ink = match b.level { 0..=19 => t.pal.danger, _ => t.pal.accent };
        c.stroke_round_rect(x + inner, y + m.dp(1.0), m.dp(18.0), m.dp(9.0), m.dp(2.5), m.dp(1.6), ink);
        c.fill_rect(x + inner + m.dp(19.0), y + m.dp(3.5), m.dp(2.0), m.dp(4.0), ink);
        c.fill_rect(x + inner + m.dp(2.6), y + m.dp(2.6), m.dp(18.0) * (b.level as f32 / 100.0), m.dp(5.8), ink);
        let lvl = format!("{}%", b.level);
        c.text_top(&f.body, &lvl, x + inner + m.dp(26.0), y - m.dp(1.0), m.dp(14.0), t.pal.text, None);
        let lw = c.text_width(&f.body, &lvl, m.dp(14.0));
        c.text_top(&f.body, fmt::charge(l, b.charge), x + inner + m.dp(26.0) + lw + m.dp(8.0), y, m.sub_px, ink, None);
        if let Some(temp) = b.temp {
            let temp = fmt::celsius(temp);
            let tw = c.text_width(&f.body, &temp, m.sub_px);
            c.text_top(&f.body, &temp, x + w - inner - tw, y, m.sub_px, t.pal.subtitle, None);
        }
        y += m.dp(26.0);
    }

    c.text_top(&f.body, l.pick(crate::texts::specs::STORAGE), x + inner, y, m.sub_px, t.pal.subtitle, None);
    if let Some((free, total)) = i.storage.as_ref().and_then(|s| s.free.map(|free| (free, s.total.max(1)))) {
        let text = format!("{} / {}", fmt::bytes(free), fmt::capacity(total));
        let tw = c.text_width(&f.body, &text, m.sub_px);
        c.text_top(&f.body, &text, x + w - inner - tw, y, m.sub_px, t.pal.subtitle, None);
        let bar_y = y + m.dp(20.0);
        let bw = w - inner * 2.0;
        c.fill_round_rect(x + inner, bar_y, bw, m.dp(6.0), m.dp(3.0), t.pal.track);
        let shown = (free as f32 / total as f32).clamp(0.0, 1.0);
        c.fill_round_rect(x + inner, bar_y, bw * shown, m.dp(6.0), m.dp(3.0), t.pal.accent);
    }
    top + h
}

/// The phone's state as three pills under the device card: the slot it
/// starts from, the data partition, and what root its boot images carry.
fn home_pills(cx: &Ctx, c: &mut Canvas, top: f32) -> f32 {
    let (t, i, s, l) = (cx.t, cx.info, cx.state, cx.state.lang);
    let m = &t.m;
    let px = m.sub_px;
    let gap = m.dp(8.0);
    let h = m.dp(26.0);
    let mut x = m.margin;
    let slot = match i.slot {
        Some(slot) => crate::texts::slot::named(l, slot.letter()),
        None => String::new(),
    };
    let data = crate::fmt::data(l, &s.data).to_string();
    let root = match &i.root.solution {
        Some(solution) => solution.clone(),
        None => l.pick(crate::texts::specs::NOT_INSTALLED).to_string(),
    };
    let entries = [
        (slot, t.pal.accent, t.pal.badge),
        (data, t.pal.info, t.pal.card),
        (root, t.pal.accent, t.pal.badge),
    ];
    for (label, fg, bg) in entries.into_iter().filter(|(text, _, _)| !text.is_empty()) {
        let w = c.text_width(&cx.f.body, &label, px) + m.dp(20.0);
        c.fill_round_rect(x, top, w, h, h / 2.0, bg);
        c.text_top(&cx.f.body, &label, x + m.dp(10.0), top + m.dp(5.0), px, fg, None);
        x += w + gap;
    }
    top + h
}

/// The height of the quick panel the top of the screen pulls down.
pub fn shade_height(t: &Theme) -> f32 {
    t.m.dp(318.0)
}

/// The quick panel pulled down from the top of the screen: the clock and the
/// battery, a brightness track and the switches most used, with a way into
/// the settings. `open` is how far down it is, 0 closed to 1 shown. Returns
/// its touches in screen coordinates.
pub fn shade(cx: &Ctx, c: &mut Canvas, open: f32, clock: &str) -> Vec<Hit> {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let m = &t.m;
    let w = m.w as f32;
    let h = shade_height(t);
    let open = open.clamp(0.0, 1.0);
    let top = -(1.0 - open) * h;
    let mut hits = Vec::new();
    // What lies under goes dark.
    c.fill_rect(0.0, 0.0, w, m.h as f32, Rgba::rgb(0, 0, 0).with_alpha((open * 120.0) as u8));
    // The panel, its bottom corners rounded.
    let r = m.card_radius;
    c.fill_rect(0.0, top, w, h - r, t.pal.bg);
    c.fill_round_rect(0.0, top + h - r * 2.0, w, r * 2.0, r, t.pal.bg);
    c.fill_round_rect(w / 2.0 - m.dp(18.0), top + m.dp(10.0), m.dp(36.0), m.dp(4.0), m.dp(2.0), t.pal.track);

    // The clock at the left, the battery at the right.
    c.text_top(&f.title, clock, m.margin, top + m.dp(26.0), m.dp(30.0), t.pal.text, None);
    if let Some(b) = &i.battery {
        let text = format!("{}%  {}", b.level, fmt::charge(l, b.charge));
        let tw = c.text_width(&f.body, &text, m.sub_px);
        c.text_top(&f.body, &text, w - m.margin - tw, top + m.dp(40.0), m.sub_px, t.pal.subtitle, None);
    }

    // The brightness track.
    let (bx, bw) = (m.margin, w - m.margin * 2.0);
    let track = Rect::new(bx, top + m.dp(92.0), bw, m.dp(24.0));
    c.fill_round_rect(track.x, track.y, track.w, track.h, track.h / 2.0, t.pal.track);
    let travel = (track.w - track.h).max(0.0);
    let kx = track.x + track.h / 2.0 + travel * s.brightness.clamp(0.0, 1.0);
    c.fill_round_rect(track.x, track.y, (kx - track.x + track.h / 2.0).max(track.h), track.h, track.h / 2.0, t.pal.accent);
    c.fill_circle(kx, track.y + track.h / 2.0, track.h / 2.0 - m.dp(5.0), Rgba::rgb(255, 255, 255));
    hits.push(Hit { rect: track, action: Action::Slider(Slider::Brightness) });

    // The switches across.
    let mut toggles: Vec<(&str, Icon, bool, Action)> = Vec::new();
    if let Some(wlan) = &s.wlan {
        toggles.push((
            l.pick(texts::page::WLAN),
            Icon::Wlan,
            !matches!(wlan.power, Power::Off | Power::Failed(_)),
            Action::Toggle(Switch::Wlan),
        ));
    }
    toggles.push((l.pick(texts::settings::FILE_TRANSFER), Icon::Usb, s.file_transfer, Action::Toggle(Switch::FileTransfer)));
    toggles.push((l.pick(texts::local::WIRELESS_TRANSFER), Icon::Globe, s.file_serve, Action::Toggle(Switch::FileServe)));
    toggles.push((l.pick(texts::theme::FOLLOW), Icon::Layers, s.follow_system, Action::Toggle(Switch::FollowSystem)));
    toggles.push((l.pick(texts::home::TORCH), Icon::Torch, s.torch, Action::Torch));
    toggles.push((l.pick(texts::home::DARK), Icon::Moon, t.dark, Action::Toggle(Switch::Dark)));
    let n = toggles.len().max(1) as f32;
    let col = w / n;
    let ty = top + m.dp(140.0);
    let side = m.dp(52.0);
    for (k, (label, icon, on, action)) in toggles.iter().enumerate() {
        let cx0 = col * (k as f32 + 0.5);
        let tx = cx0 - side / 2.0;
        let ink = if *on { Rgba::rgb(255, 255, 255) } else { t.pal.text };
        c.fill_round_rect(tx, ty, side, side, m.dp(16.0), if *on { t.pal.accent } else { t.pal.card });
        icons::glyph(c, *icon, cx0, ty + side / 2.0, m.dp(22.0), ink);
        let lw = c.text_width(&f.body, label, m.sub_px);
        let ink_l = if *on { t.pal.text } else { t.pal.subtitle };
        c.text_top(&f.body, label, cx0 - lw / 2.0, ty + side + m.dp(8.0), m.sub_px, ink_l, None);
        hits.push(Hit { rect: Rect::new(col * k as f32, ty - m.dp(6.0), col, side + m.dp(40.0)), action: *action });
    }

    // The way into the settings.
    let sy = top + m.dp(248.0);
    let sh = m.dp(48.0);
    c.fill_round_rect(bx, sy, bw, sh, m.dp(14.0), t.pal.card);
    c.text_top(&f.body, l.pick(texts::page::SETTINGS), bx + m.dp(16.0), sy + m.dp(14.0), m.row_title_px, t.pal.text, None);
    widgets::chevron(c, t, bx + bw - m.dp(24.0), sy + sh / 2.0, t.pal.chevron);
    hits.push(Hit { rect: Rect::new(bx, sy, bw, sh), action: Action::Open(Screen::Settings) });

    hits
}

pub fn home(cx: &Ctx) -> Frame {
    home_with_active(cx, None)
}

/// [`home`] with `active` screen highlighted for split-pane navigation sidebars.
/// The official upstream theme draws the upstream home; the four madrid
/// themes keep their card home.
pub fn home_with_active(cx: &Ctx, active: Option<Screen>) -> Frame {
    if cx.state.upstream_ui() {
        home_upstream(cx, active)
    } else {
        home_madrid(cx, active)
    }
}

/// The upstream home, laid out like the stock Settings root: title, search
/// bar, a device card and grouped list rows, including the quick tools in
/// the order the settings keep.
fn home_upstream(cx: &Ctx, active: Option<Screen>) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let bar = Rect::new(t.m.margin, t.m.content_top, t.m.w as f32 - t.m.margin * 2.0, t.m.search_h);
    let mut y = bar.y + bar.h + t.m.after_search;
    let cards_top = y;
    let fold = Fold { bar, hint: l.pick(texts::search::HINT), span: cards_top - bar.y };
    out.push(Hit { rect: bar, action: Action::Open(Screen::Search) });

    let sub = match &i.os_version {
        Some(v) => format!("{} · {v}", i.codename),
        None => i.codename.clone(),
    };
    let low = match i.battery.as_ref().and_then(skyward_install::battery_refusal) {
        Some(Refusal::Battery { level, charging }) => Some(fmt::battery_low(l, level, charging)),
        _ => None,
    };
    let next = match (i.slot, &cx.state.boot_slots) {
        (Some(now), Some(Ok(slots))) if slots.active != now => Some(fmt::next_boot(l, slots.active, now)),
        _ => None,
    };
    let mut rows = Vec::new();
    let mut opens = Vec::new();
    if let Some((title, note)) = &low {
        rows.push(Row::new(title).icon(RED, Icon::Battery).subtitle(note).trail(Trail::None));
        opens.push(None);
    }
    if let Some(note) = fmt::snapshot_note(l, &i.snapshot) {
        rows.push(Row::new(fmt::snapshot(l, &i.snapshot)).icon(ORANGE, Icon::Layers).subtitle(note).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Update)));
    }
    if let Some((title, note)) = &next {
        rows.push(Row::new(title).icon(ORANGE, Icon::Power).subtitle(note).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Slot)));
    }
    if cx.state.system_notice.is_some() {
        let why = l.pick(texts::home::TAP_TO_SEE_WHY);
        rows.push(Row::new(l.pick(texts::systems::SECOND_FAILED)).icon(RED, Icon::Systems).subtitle(why).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Systems)));
    }
    for missing in &cx.state.missing {
        use texts::home::missing as said;
        let title = l.pick(match missing {
            Missing::Vibration => said::VIBRATION,
            Missing::Brightness => said::BRIGHTNESS,
            Missing::Settings => said::SETTINGS,
            Missing::Details => said::DETAILS,
        });
        rows.push(Row::new(title).icon(ORANGE, Icon::Log).subtitle(l.pick(said::WHY)).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Logs)));
    }
    let card_active = if active == Some(Screen::About) {
        Some(0)
    } else {
        opens.iter().position(|open| active.is_some_and(|a| *open == Some(Action::Open(a)))).map(|k| k + 1)
    };
    let card = widgets::device_card_active(&mut c, t, f, y, &i.model, &sub, &rows, card_active);
    out.push(Hit { rect: card.rows[0], action: Action::Open(Screen::About) });
    out.extend(card.rows[1..].iter().zip(&opens).filter_map(|(&rect, open)| open.map(|action| Hit { rect, action })));
    y = card.bottom + t.m.card_gap;

    // WLAN and dual boot lead on the stock Settings root when present.
    let mut rows = Vec::new();
    let mut opens = Vec::new();
    if let Some(w) = &cx.state.wlan {
        rows.push(Row::new(l.pick(texts::page::WLAN)).icon(BLUE, Icon::Wlan).trail(Trail::Value(fmt::wlan_value(l, w))));
        opens.push(Action::Open(Screen::Wlan));
    }
    let starts = systems_value(cx);
    if cx.state.offers(Screen::Systems) {
        let row = Row::new(l.pick(texts::page::DUAL_BOOT)).icon(PURPLE, Icon::Systems);
        rows.push(match &starts {
            Some(value) => row.trail(Trail::Value(value)),
            None => row,
        });
        opens.push(Action::Open(Screen::Systems));
    }
    if !rows.is_empty() {
        let first_active = opens.iter().position(|open| active.is_some_and(|a| *open == Action::Open(a)));
        let first = widgets::list_active(&mut c, t, f, y, &rows, first_active);
        out.extend(hits(&first.rows, &opens));
        y = first.bottom + t.m.card_gap;
    }

    // The quick tools as grouped list rows, in the order the drag handles
    // in QuickTools keep, with the switches' hidden tools left out.
    y = widgets::section(&mut c, t, f, y, l.pick(texts::page::TOOLS));
    let entries: Vec<(QuickTool, Option<String>)> = QuickTool::ordered(cx.state)
        .into_iter()
        .filter(|&tool| quick_tool_shown(cx.state, tool))
        .map(|tool| {
            let value = match tool {
                QuickTool::Wlan => cx.state.wlan.as_ref().map(|wl| fmt::wlan_value(l, wl).to_string()),
                QuickTool::Decrypt => Some(fmt::data(l, &cx.state.data).to_string()),
                _ => None,
            };
            (tool, value)
        })
        .collect();
    let mut tool_rows: Vec<Row> = Vec::new();
    let mut tool_screens: Vec<Action> = Vec::new();
    for (tool, value) in &entries {
        let (color, icon) = quick_tool_mark(*tool);
        let row = Row::new(quick_tool_title(*tool, l)).icon(color, icon);
        tool_rows.push(match value.as_deref() {
            Some(value) => row.trail(Trail::Value(value)),
            None => row,
        });
        tool_screens.push(Action::Open(tool.screen()));
    }
    if !tool_rows.is_empty() {
        let tool_active = active.and_then(|a| tool_screens.iter().position(|&s| s == Action::Open(a)));
        let tools = widgets::list_active(&mut c, t, f, y, &tool_rows, tool_active);
        out.extend(hits(&tools.rows, &tool_screens));
        y = tools.bottom + t.m.card_gap;
    }

    let target = l.pick(REBOOT_TARGETS[cx.state.reboot].0);
    let system_screens = [Screen::Wipe, Screen::Advanced, Screen::Settings, Screen::Reboot];
    let system_active = active.and_then(|a| system_screens.iter().position(|&s| s == a));
    let system = widgets::list_active(&mut c, t, f, y, &[
        Row::new(l.pick(texts::page::WIPE)).icon(RED, Icon::Wipe),
        Row::new(l.pick(texts::page::ADVANCED)).icon(SLATE, Icon::More),
        Row::new(l.pick(texts::page::SETTINGS)).icon(SLATE, Icon::Gear),
        Row::new(l.pick(texts::page::REBOOT)).icon(ORANGE, Icon::Power).trail(Trail::Value(target)),
    ], system_active);
    out.extend(hits(&system.rows, &system_screens.map(Action::Open)));
    let height = fitted(t, system.bottom).max(t.m.h + fold.span.ceil() as u32);
    Frame { back: false, fold: Some(fold), ..Frame::new(t, c.crop_height(height), out, HOME_TITLE, cards_top) }
}

/// What the home page says beside its entry to the systems: the one that
/// starts, where a second system is installed, once they are read.
fn systems_value(cx: &Ctx) -> Option<String> {
    let l = cx.state.lang;
    match &cx.state.systems {
        Some(Ok(systems)) => Some(match (&systems.other, starting(systems)) {
            (None, _) => l.pick(texts::home::NO_SECOND_SYSTEM).into(),
            (Some(_), Who::Installed) => systems.installed.name.clone(),
            (Some(other), Who::Other) => other.name.clone(),
        }),
        _ => None,
    }
}

/// The madrid card home, used by the four themes after the upstream one.
fn home_madrid(cx: &Ctx, active: Option<Screen>) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    paint_wallpaper(&mut c, &t, cx.state.wallpaper);
    let mut out = Vec::new();
    // No title on this page, so the card starts right under the status bar
    // instead of where a page with one leaves room for its title.
    let top = t.m.dp(84.0);
    let mut y = top;
    let cards_top = top;

    let sub = match &i.os_version {
        Some(v) => format!("{} · {v}", i.codename),
        None => i.codename.clone(),
    };
    // Under the phone's name the card holds only what asks for something to
    // be done: a battery too low to install on, an update waiting to merge,
    // and a restart into the slot the system does not run from now.
    let low = match i.battery.as_ref().and_then(skyward_install::battery_refusal) {
        Some(Refusal::Battery { level, charging }) => Some(fmt::battery_low(l, level, charging)),
        _ => None,
    };
    let next = match (i.slot, &cx.state.boot_slots) {
        (Some(now), Some(Ok(slots))) if slots.active != now => Some(fmt::next_boot(l, slots.active, now)),
        _ => None,
    };
    let mut rows = Vec::new();
    let mut opens = Vec::new();
    if let Some((title, note)) = &low {
        rows.push(Row::new(title).icon(RED, Icon::Battery).subtitle(note).trail(Trail::None));
        opens.push(None);
    }
    if let Some(note) = fmt::snapshot_note(l, &i.snapshot) {
        rows.push(Row::new(fmt::snapshot(l, &i.snapshot)).icon(ORANGE, Icon::Layers).subtitle(note).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Update)));
    }
    if let Some((title, note)) = &next {
        rows.push(Row::new(title).icon(ORANGE, Icon::Power).subtitle(note).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Slot)));
    }
    if cx.state.system_notice.is_some() {
        let why = l.pick(texts::home::TAP_TO_SEE_WHY);
        rows.push(Row::new(l.pick(texts::systems::SECOND_FAILED)).icon(RED, Icon::Systems).subtitle(why).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Systems)));
    }
    // What the recovery started without, each with the way to the log
    // that says why.
    for missing in &cx.state.missing {
        use texts::home::missing as said;
        let title = l.pick(match missing {
            Missing::Vibration => said::VIBRATION,
            Missing::Brightness => said::BRIGHTNESS,
            Missing::Settings => said::SETTINGS,
            Missing::Details => said::DETAILS,
        });
        rows.push(Row::new(title).icon(ORANGE, Icon::Log).subtitle(l.pick(said::WHY)).trail(Trail::Arrow));
        opens.push(Some(Action::Open(Screen::Logs)));
    }
    // ---- Card-style home: neutral graphite cards on the theme's own ground.
    // No decorative glow: hierarchy comes from the card sizes, the tall
    // Install card on the same card ground as the rest, and the quiet
    // hairline grid below it.
    let m = &t.m;
    let x = m.margin;
    let w = m.w as f32 - x * 2.0;
    let r_card = m.dp(16.0);
    let hair = m.dp(0.67);
    let accent = t.pal.accent;
    let edge = mix(t.pal.card, t.pal.text, if t.dark { 0.10 } else { 0.08 });
    let hairline = mix(t.pal.card, t.pal.text, if t.dark { 0.12 } else { 0.10 });
    let tile = mix(t.pal.card, t.pal.text, if t.dark { 0.025 } else { 0.02 });
    let tile_edge = mix(tile, t.pal.text, if t.dark { 0.08 } else { 0.07 });
    let pad = m.dp(16.67);

    // ===== compact top row: device card + battery card =====
    let top_gap = m.dp(6.67);
    let th = m.dp(126.67);
    let left_w = (w - top_gap) * 0.6197;
    let right_x = x + left_w + top_gap;
    let right_w = w - top_gap - left_w;
    let left_pad = m.dp(14.67);
    let lx = x + left_pad;
    let inner_x = x + pad;

    c.fill_round_rect(x, top, left_w, th, r_card, t.pal.card);
    c.stroke_round_rect(x, top, left_w, th, r_card, hair, edge);
    c.text_vc(&f.body, "Skyward 0.6.1", lx, top + m.dp(12.0), m.dp(8.0), t.pal.subtitle, None);
    c.text_vc(&f.strong, &i.model, lx, top + m.dp(30.67), m.dp(19.33), t.pal.text, Some(left_w - left_pad * 2.0));
    c.text_vc(&f.body, &sub, lx, top + m.dp(47.67), m.dp(9.0), t.pal.subtitle, Some(left_w - left_pad * 2.0));
    c.fill_rect(lx, top + m.dp(59.33), left_w - left_pad * 2.0, hair, hairline);

    c.text_vc(&f.body, l.pick(texts::specs::STORAGE), lx, top + m.dp(68.33), m.dp(8.33), t.pal.subtitle, None);
    let bar_w = left_w - left_pad * 2.0;
    if let Some((free, total)) = i.storage.as_ref().and_then(|s| s.free.map(|free| (free, s.total.max(1)))) {
        let text = format!("{} / {}", fmt::bytes(free), fmt::capacity(total));
        let vw = c.text_width(&f.body, &text, m.dp(8.33));
        c.text_vc(&f.body, &text, lx + bar_w - vw, top + m.dp(68.33), m.dp(8.33), t.pal.text, None);
        let bar_y = top + m.dp(78.67);
        let bar_h = m.dp(4.0);
        c.fill_round_rect(lx, bar_y, bar_w, bar_h, bar_h / 2.0, t.pal.track);
        let shown = (free as f32 / total as f32).clamp(0.0, 1.0);
        c.fill_round_rect(lx, bar_y, bar_w * shown, bar_h, bar_h / 2.0, accent);
    }

    let pill_y = top + m.dp(92.67);
    let pill_h = m.dp(15.33);
    let pill_px = m.dp(8.0);
    let mut pill_x = lx;
    let slot_text = i.slot.map(|slot| crate::texts::slot::named(l, slot.letter()));
    let data_text = fmt::data(l, &cx.state.data).to_string();
    let root_text = i.root.solution.clone().unwrap_or_else(|| l.pick(crate::texts::specs::NOT_INSTALLED).to_string());
    for (text, dot) in [
        (slot_text, accent),
        (Some(data_text), t.pal.text),
        (Some(root_text), accent),
    ] {
        if let Some(text) = text {
            let tw = c.text_width(&f.body, &text, pill_px);
            let pw = tw + m.dp(19.33);
            c.fill_round_rect(pill_x, pill_y, pw, pill_h, pill_h / 2.0, mix(t.pal.card, t.pal.text, 0.05));
            c.stroke_round_rect(pill_x, pill_y, pw, pill_h, pill_h / 2.0, hair, mix(t.pal.card, t.pal.text, 0.12));
            c.fill_circle(pill_x + m.dp(6.67), pill_y + pill_h / 2.0, m.dp(2.0), dot);
            c.text_vc(&f.body, &text, pill_x + m.dp(14.33), pill_y + pill_h / 2.0, pill_px, t.pal.text, None);
            pill_x += pw + m.dp(4.0);
        }
    }

    let na = "—".to_string();
    let health = i.battery.as_ref().and_then(|b| match (b.full, b.design) {
        (Some(full), Some(design)) if design > 0 => Some(format!("{}%", (full * 100 + design / 2) / design)),
        _ => None,
    }).unwrap_or_else(|| na.clone());
    let cycles = i.battery.as_ref().and_then(|b| b.cycles.map(|n| texts::specs::cycles(l, n))).unwrap_or_else(|| na.clone());
    let temp = i.battery.as_ref().and_then(|b| b.temp.map(fmt::celsius)).unwrap_or_else(|| na.clone());
    let voltage = i.battery.as_ref().and_then(|b| b.voltage.map(fmt::volts)).unwrap_or_else(|| na.clone());

    // the battery card: the ring, its two lines of health numbers
    c.fill_round_rect(right_x, top, right_w, th, r_card, t.pal.card);
    c.stroke_round_rect(right_x, top, right_w, th, r_card, hair, edge);
    c.text_vc(&f.body, l.pick(texts::about::BATTERY), right_x + m.dp(10.67), top + m.dp(12.0), m.dp(8.0), t.pal.subtitle, None);
    let ring_cx = right_x + right_w / 2.0;
    let ring_cy = top + m.dp(48.67);
    let ring_r = m.dp(20.67);
    let ring_t = m.dp(3.67);
    c.stroke_circle(ring_cx, ring_cy, ring_r, ring_t, t.pal.track);
    if let Some(b) = &i.battery {
        let level = b.level.min(100);
        let sweep = std::f32::consts::TAU * level as f32 / 100.0;
        if sweep > 0.0 {
            c.stroke_arc(ring_cx, ring_cy, ring_r, -std::f32::consts::FRAC_PI_2, sweep, ring_t, accent);
        }
        c.text_center(&f.heading, &format!("{level}%"), ring_cx, ring_cy - m.dp(4.0), m.dp(13.33), t.pal.text);
        c.text_center(&f.body, fmt::charge(l, b.charge), ring_cx, ring_cy + m.dp(9.0), m.dp(6.33), accent);
    } else {
        c.text_center(&f.heading, "--", ring_cx, ring_cy, m.dp(13.33), t.pal.subtitle);
    }
    let line1 = format!("{} {}  ·  {} {}", l.pick(texts::specs::HEALTH), health, l.pick(texts::specs::CHARGE_CYCLES), cycles);
    c.text_center_in(&f.body, &line1, ring_cx, top + m.dp(95.0), m.dp(8.33), mix(t.pal.text, t.pal.subtitle, 0.15), right_w - m.dp(16.0));
    let line2 = format!("{} {}  ·  {} {}", l.pick(texts::specs::TEMPERATURE), temp, l.pick(texts::specs::VOLTAGE), voltage);
    c.text_center_in(&f.body, &line2, ring_cx, top + m.dp(108.67), m.dp(8.33), mix(t.pal.text, t.pal.subtitle, 0.15), right_w - m.dp(16.0));
    out.push(Hit { rect: Rect::new(x, top, w, th), action: Action::Open(Screen::About) });

    // one slim note card for the hardware, system and security facts
    let dy = top + th + m.dp(6.67);
    let dh = m.dp(53.33);
    let strip_bg = if t.dark { mix(t.pal.card, Rgba::rgb(0, 0, 0), 0.25) } else { t.pal.card };
    c.fill_round_rect(x, dy, w, dh, m.dp(10.67), strip_bg);
    c.stroke_round_rect(x, dy, w, dh, m.dp(10.67), hair, edge);
    let strip_pad = m.dp(14.67);
    let soc_text = soc(l, i).unwrap_or("—").to_string();
    let mut facts: Vec<String> = Vec::new();
    if let Some(ram) = i.ram_kib {
        facts.push(format!("{} RAM", fmt::ram(ram).replace(' ', "")));
    }
    if let (Some(screen), Some(panel)) = (i.screen, i.panel) {
        facts.push(format!("{screen:.1}″ {}×{}", panel.0, panel.1));
    }
    let hw_right = facts.join(" · ");
    c.text_vc(&f.heading, &soc_text, x + strip_pad, dy + m.dp(14.0), m.dp(8.67), mix(t.pal.text, t.pal.subtitle, 0.15), None);
    let hw_w = c.text_width(&f.body, &hw_right, m.dp(8.0));
    c.text_vc(&f.body, &hw_right, x + w - strip_pad - hw_w, dy + m.dp(14.0), m.dp(8.0), t.pal.subtitle, None);
    let mut sys_parts: Vec<String> = Vec::new();
    if let Some(android) = &i.android {
        sys_parts.push(format!("Android {android}"));
    }
    if let Some(p) = &i.security_patch {
        sys_parts.push(format!("{} {:04}-{:02}-{:02}", l.pick(texts::install::SECURITY_PATCH), p.year, p.month, p.day));
    }
    if let Some(kernel) = &i.kernel {
        sys_parts.push(format!("{} {}", l.pick(texts::specs::KERNEL_VERSION), kernel.split('-').next().unwrap_or(kernel)));
    }
    let sys_line = sys_parts.join(" · ");
    c.text_vc(&f.body, &sys_line, x + strip_pad, dy + m.dp(27.67), m.dp(8.33), mix(t.pal.text, t.pal.subtitle, 0.10), Some(w - strip_pad * 2.0));
    let mut sec_parts: Vec<String> = Vec::new();
    if let Some(unlocked) = i.boot.unlocked {
        sec_parts.push(format!("Bootloader {}", l.pick(if unlocked { texts::specs::UNLOCKED } else { texts::specs::LOCKED })));
    }
    if let Some(verified) = &i.boot.verified {
        sec_parts.push(format!("{} {}", l.pick(texts::specs::VERIFIED_BOOT), fmt::verified(l, verified)));
    }
    let sec_line = sec_parts.join(" · ");
    c.text_vc(&f.body, &sec_line, x + strip_pad, dy + m.dp(41.33), m.dp(8.33), accent, Some(w - strip_pad * 2.0));
    let mut y = dy + dh;

    // ===== install hero: big title, format chips, and a dark arrow button =====
    let install_y = y + m.dp(8.0);
    let install_h = m.dp(110.0);
    c.fill_round_rect(x, install_y, w, install_h, r_card, t.pal.card);
    c.stroke_round_rect(x, install_y, w, install_h, r_card, hair, edge);
    c.text_vc(&f.strong, l.pick(texts::page::INSTALL), inner_x, install_y + m.dp(33.67), m.dp(28.0), t.pal.text, None);
    c.text_vc(&f.body, l.pick(texts::home::TILE_INSTALL), inner_x, install_y + m.dp(61.0), m.dp(10.33), t.pal.subtitle, None);
    let mut chip_x = inner_x;
    let chip_y = install_y + m.dp(74.67);
    let chip_h = m.dp(15.33);
    for label in ["ZIP", "IMG", "OTA"] {
        let chip_px = m.dp(8.0);
        let tw = c.text_width(&f.body, label, chip_px);
        let cw = tw + m.dp(14.0);
        c.fill_round_rect(chip_x, chip_y, cw, chip_h, chip_h / 2.0, mix(t.pal.card, t.pal.text, 0.05));
        c.stroke_round_rect(chip_x, chip_y, cw, chip_h, chip_h / 2.0, hair, mix(t.pal.card, t.pal.text, 0.12));
        c.text_center(&f.body, label, chip_x + cw / 2.0, chip_y + chip_h / 2.0, chip_px, t.pal.text);
        chip_x += cw + m.dp(4.0);
    }
    let bs = m.dp(64.0);
    let bxx = x + w - m.dp(13.33) - bs;
    let byy = install_y + (install_h - bs) / 2.0;
    let icon_bg = mix(accent, Rgba::rgb(0, 0, 0), 0.82);
    c.fill_round_rect(bxx, byy, bs, bs, m.dp(18.67), icon_bg);
    c.stroke_round_rect(bxx, byy, bs, bs, m.dp(18.67), hair, mix(icon_bg, accent, 0.30));
    icons::glyph(&mut c, Icon::Install, bxx + bs / 2.0, byy + bs / 2.0, m.dp(34.67), mix(accent, Rgba::rgb(255, 255, 255), 0.35));
    out.push(Hit { rect: Rect::new(x, install_y, w, install_h), action: Action::Open(Screen::Install) });
    y = install_y + install_h + m.dp(8.0);

    // ===== three quiet action cards =====
    let ay = y;
    let ah = m.dp(104.0);
    let action_gap = m.dp(6.67);
    let cw = (w - action_gap * 2.0) / 3.0;
    let blue = Rgba::rgb(0x5c, 0x9b, 0xff);
    let green = Rgba::rgb(0x3d, 0xcd, 0x96);
    let amber = Rgba::rgb(0xf0, 0xaa, 0x55);
    let actions = [
        (l.pick(texts::page::BACKUP), l.pick(texts::home::TILE_BACKUP), Icon::Backup, blue, Screen::Backup),
        (l.pick(texts::page::RESTORE), l.pick(texts::home::TILE_RESTORE), Icon::Restore, green, Screen::Restore),
        (l.pick(texts::page::REBOOT), l.pick(texts::home::TILE_REBOOT), Icon::Power, amber, Screen::Reboot),
    ];
    for (k, (title, detail, icon, color, screen)) in actions.iter().enumerate() {
        let bx = x + (cw + action_gap) * k as f32;
        c.fill_round_rect(bx, ay, cw, ah, m.dp(13.33), t.pal.card);
        c.stroke_round_rect(bx, ay, cw, ah, m.dp(13.33), hair, edge);
        let icx = bx + m.dp(27.33);
        let icy = ay + m.dp(26.33);
        c.fill_circle(icx, icy, m.dp(16.0), mix(t.pal.card, *color, if t.dark { 0.20 } else { 0.13 }));
        icons::glyph(&mut c, *icon, icx, icy, m.dp(17.0), *color);
        widgets::chevron(&mut c, t, bx + cw - m.dp(18.0), ay + m.dp(26.0), t.pal.chevron);
        c.text_vc(&f.heading, title, bx + m.dp(11.33), ay + m.dp(68.67), m.dp(15.33), t.pal.text, None);
        c.text_vc(&f.body, detail, bx + m.dp(11.33), ay + m.dp(87.33), m.dp(9.0), t.pal.subtitle, None);
        out.push(Hit { rect: Rect::new(bx, ay, cw, ah), action: Action::Open(*screen) });
    }
    y = ay + ah + m.dp(20.0);

    if !rows.is_empty() {
        let alerts = widgets::list_active(&mut c, t, f, y, &rows, None);
        for (&rect, open) in alerts.rows.iter().zip(&opens) {
            if let Some(action) = open {
                out.push(Hit { rect, action: *action });
            }
        }
        y = alerts.bottom + m.card_gap;
    }

    // ===== tools, a quiet 2-column grid inside one card =====
    let mut tools: Vec<(QuickTool, String, Icon, Option<String>, Action, Rgba)> = Vec::new();
    for tool in QuickTool::ordered(&cx.state) {
        if !quick_tool_shown(&cx.state, tool) {
            continue;
        }
        let (tint, icon) = quick_tool_mark(tool);
        let value = match tool {
            QuickTool::Wlan => cx.state.wlan.as_ref().map(|wl| fmt::wlan_value(l, wl).to_string()),
            QuickTool::Decrypt => Some(fmt::data(l, &cx.state.data).to_string()),
            _ => None,
        };
        tools.push((tool, quick_tool_title(tool, l).to_string(), icon, value, Action::Open(tool.screen()), tint));
    }
    // The tools turned off in the settings stay off this card.
    tools.retain(|(tool, ..)| !cx.state.tools_hidden.iter().any(|hidden| hidden == tool.name()));

    let tools_y = y;
    let cell_x = x + m.dp(8.0);
    let cell_gap = m.dp(6.0);
    let cell_w = (w - m.dp(16.0) - cell_gap) / 2.0;
    let cell_h = m.dp(78.67);
    let grid_rows = (tools.len() + 1) / 2;
    let tools_h = if tools.is_empty() {
        m.dp(32.0) + m.dp(30.0) + m.dp(8.0)
    } else {
        m.dp(32.0) + grid_rows as f32 * cell_h + grid_rows.saturating_sub(1) as f32 * cell_gap + m.dp(8.0)
    };
    let tools_bg = if t.dark { mix(t.pal.card, Rgba::rgb(0, 0, 0), 0.25) } else { t.pal.card };
    c.fill_round_rect(x, tools_y, w, tools_h, r_card, tools_bg);
    c.stroke_round_rect(x, tools_y, w, tools_h, r_card, hair, edge);
    c.text_vc(&f.heading, l.pick(texts::page::TOOLS), x + pad, tools_y + m.dp(17.0), m.dp(10.0), mix(t.pal.text, t.pal.subtitle, 0.2), None);
    let count_text = format!("{}", tools.len());
    let count_w = c.text_width(&f.body, &count_text, m.dp(8.0));
    c.text_vc(&f.body, &count_text, x + w - pad - count_w, tools_y + m.dp(17.0), m.dp(8.0), t.pal.value, None);
    if tools.is_empty() {
        c.text_vc(&f.body, l.pick(texts::quick_tools::EMPTY), x + pad, tools_y + m.dp(47.0), m.dp(9.0), t.pal.subtitle, Some(w - pad * 2.0));
    }

    let cell_y0 = tools_y + m.dp(32.0);
    for (k, (_, title, icon, value, action, tint)) in tools.iter().enumerate() {
        let col = k % 2;
        let row = k / 2;
        let tx = cell_x + (cell_w + cell_gap) * col as f32;
        let ty = cell_y0 + (cell_h + cell_gap) * row as f32;
        let active_tile = active.is_some_and(|a| *action == Action::Open(a));
        let tile_fill = if active_tile { mix(tile, accent, 0.10) } else { tile };
        let tile_stroke = if active_tile { accent } else { tile_edge };
        c.fill_round_rect(tx, ty, cell_w, cell_h, m.dp(10.0), tile_fill);
        c.stroke_round_rect(tx, ty, cell_w, cell_h, m.dp(10.0), hair, tile_stroke);
        let icx = tx + m.dp(21.0);
        let icy = ty + cell_h / 2.0;
        c.fill_circle(icx, icy, m.dp(14.0), mix(tile, *tint, if t.dark { 0.22 } else { 0.12 }));
        let gsize = match icon {
            Icon::Wlan => m.dp(18.67),
            Icon::Gear => m.dp(13.33),
            _ => m.dp(15.33),
        };
        icons::glyph(&mut c, *icon, icx, icy, gsize, *tint);
        let ink = if *action == Action::Open(Screen::Wipe) { t.pal.danger } else { t.pal.text };
        let value_px = m.dp(9.0);
        let mut vw = 0.0;
        if let Some(value) = value {
            vw = c.text_width(&f.body, value, value_px);
            c.text_vc(&f.body, value, tx + cell_w - m.dp(22.0) - vw, icy, value_px, t.pal.subtitle, None);
        }
        let title_max = (cell_w - m.dp(42.67) - m.dp(22.0) - vw - if vw > 0.0 { m.dp(4.0) } else { 0.0 }).max(m.dp(20.0));
        c.text_vc(&f.heading, &title, tx + m.dp(42.67), icy, m.dp(14.33), ink, Some(title_max));
        widgets::chevron(&mut c, t, tx + cell_w - m.dp(12.0), icy, t.pal.chevron);
        out.push(Hit { rect: Rect::new(tx, ty, cell_w, cell_h), action: *action });
    }

    let footer_y = tools_y + tools_h + m.dp(8.0);
    c.text_center(&f.body, &format!("Skyward Recovery {VERSION}"), x + w / 2.0, footer_y, m.dp(8.0), t.pal.value);
    let bottom = footer_y + m.dp(10.0);
    // However little it holds, the page scrolls far enough to fold its bar away.
    let height = fitted(t, bottom);
    Frame { back: false, header: false, fold: None, ..Frame::new(t, c.crop_height(height), out, HOME_TITLE, cards_top) }
}
/// Root's own page: the managers installed, their modules, and the switch
/// that patches the new slot after an install.
pub fn root(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();

    // KernelSU and Magisk as two cards with their big tile, the version
    // under the name and whether they are installed under it.
    let kernel = match &s.kernel_su {
        Some(Ok(st)) if st.installed => (st.version.as_deref(), true),
        Some(Ok(_)) | Some(Err(_)) => (None, false),
        None => (None, false),
    };
    let magisk = match &s.magisk {
        Some(Ok(st)) if st.installed => (st.version.as_deref(), true),
        Some(Ok(_)) | Some(Err(_)) => (None, false),
        None => (None, false),
    };
    let mut y = root_card(cx, &mut c, top, l.pick(texts::kernel_su::TITLE), kernel.0, kernel.1, Rgba::rgb(0x1e, 0x11, 0x0d), Icon::KernelSu);
    out.push(Hit { rect: Rect::new(t.m.margin, top, t.m.w as f32 - t.m.margin * 2.0, y - top), action: Action::Open(Screen::KernelSu) });
    y += t.m.card_gap;
    let top2 = y;
    y = root_card(cx, &mut c, y, l.pick(texts::magisk::TITLE), magisk.0, magisk.1, Rgba::rgb(0x00, 0xaf, 0x9c), Icon::Magisk);
    out.push(Hit { rect: Rect::new(t.m.margin, top2, t.m.w as f32 - t.m.margin * 2.0, y - top2), action: Action::Open(Screen::Magisk) });
    y += t.m.card_gap;

    // The module entries, as a list row like the other pages'.
    let modules = modules_value(cx);
    let mods = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::modules::TITLE)).icon(PURPLE, Icon::Layers).trail(modules.as_deref().map_or(Trail::Arrow, Trail::Value)),
    ]);
    out.extend(hits(&mods.rows, &[Action::Open(Screen::Modules)]));
    let section = widgets::section(&mut c, t, f, mods.bottom + t.m.card_gap, l.pick(texts::root::AUTO_PATCH));
    let choices = [AutoRoot::None, AutoRoot::KernelSu, AutoRoot::Magisk];
    let labels = [l.pick(texts::root::NONE), l.pick(texts::kernel_su::TITLE), l.pick(texts::magisk::TITLE)];
    let auto_rows: Vec<Row> = choices
        .iter()
        .zip(labels)
        .map(|(choice, label)| Row::new(label).trail(Trail::Check(s.auto_root == *choice)))
        .collect();
    let auto = widgets::list(&mut c, t, f, section, &auto_rows);
    out.extend(hits(&auto.rows, &choices.map(Action::SetAutoRoot)));
    let y = widgets::footnote(&mut c, t, f, auto.bottom, l.pick(texts::root::AUTO_PATCH_NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::root::TITLE), top)
}

/// One root manager's card: its tile at the left, the name with the version
/// under it and the state under that, and the arrow to its page.
#[allow(clippy::too_many_arguments)]
fn root_card(cx: &Ctx, c: &mut Canvas, top: f32, title: &str, version: Option<&str>, installed: bool, color: Rgba, icon: Icon) -> f32 {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let m = &t.m;
    let (x, w) = (m.margin, m.w as f32 - m.margin * 2.0);
    let h = m.dp(88.0);
    c.fill_round_rect(x, top, w, h, m.card_radius, t.pal.card);
    let tile = m.dp(52.0);
    let tx = x + m.inner;
    let ty = top + (h - tile) / 2.0;
    c.fill_round_rect(tx, ty, tile, tile, m.dp(14.0), color);
    crate::icons::glyph(c, icon, tx + tile / 2.0, ty + tile / 2.0, tile * 0.62, Rgba::rgb(255, 255, 255));
    let tx0 = tx + tile + m.dp(16.0);
    let room = x + w - m.inner - m.dp(28.0) - tx0;
    c.text_top(&f.title, title, tx0, top + m.dp(14.0), m.dp(18.0), t.pal.text, Some(room));
    let state = if installed { l.pick(texts::kernel_su::INSTALLED) } else { l.pick(texts::kernel_su::NOT_INSTALLED) };
    let ink = if installed { t.pal.accent } else { t.pal.subtitle };
    if let Some(v) = version {
        c.text_top(&f.body, v, tx0, top + m.dp(38.0), m.sub_px, t.pal.subtitle, Some(room));
        c.text_top(&f.body, state, tx0, top + m.dp(58.0), m.sub_px, ink, Some(room));
    } else {
        c.text_top(&f.body, state, tx0, top + m.dp(44.0), m.sub_px, ink, Some(room));
    }
    widgets::chevron(c, t, x + w - m.dp(22.0), top + h / 2.0, t.pal.chevron);
    top + h
}

/// What the page says beside its KernelSU entry once it has been read.
fn kernel_su_value(cx: &Ctx) -> Option<String> {
    let l = cx.state.lang;
    match &cx.state.kernel_su {
        None => None,
        Some(Err(_)) => Some(l.pick(texts::kernel_su::NOT_READ).to_string()),
        Some(Ok(status)) if status.installed => Some(status.version.clone().unwrap_or_else(|| l.pick(texts::kernel_su::INSTALLED).to_string())),
        Some(Ok(_)) => Some(l.pick(texts::kernel_su::NOT_INSTALLED).to_string()),
    }
}

/// What the page says beside its Magisk entry once it has been read.
fn magisk_value(cx: &Ctx) -> Option<String> {
    let l = cx.state.lang;
    match &cx.state.magisk {
        None => None,
        Some(Err(_)) => Some(l.pick(texts::kernel_su::NOT_READ).to_string()),
        Some(Ok(status)) if status.installed => Some(status.version.clone().unwrap_or_else(|| l.pick(texts::kernel_su::INSTALLED).to_string())),
        Some(Ok(_)) => Some(l.pick(texts::kernel_su::NOT_INSTALLED).to_string()),
    }
}

/// What the page says beside its Root entry: the manager installed, if one
/// has been read.
fn root_value(cx: &Ctx) -> Option<&'static str> {
    let l = cx.state.lang;
    match (&cx.state.kernel_su, &cx.state.magisk) {
        (Some(Ok(k)), _) if k.installed => Some(l.pick(texts::kernel_su::TITLE)),
        (_, Some(Ok(m))) if m.installed => Some(l.pick(texts::magisk::TITLE)),
        (Some(Ok(_)), Some(Ok(_))) => Some(l.pick(texts::kernel_su::NOT_INSTALLED)),
        _ => None,
    }
}

/// What the page says beside its module entry once the folders are read.
fn modules_value(cx: &Ctx) -> Option<String> {
    let l = cx.state.lang;
    match &cx.state.modules {
        None => None,
        Some(Err(_)) => Some(l.pick(texts::modules::NOT_READ).to_string()),
        Some(Ok(list)) => Some(list.len().to_string()),
    }
}

/// What the advanced page says beside its system update entry: a download
/// under way or waiting for the network, a newer system found, or where an
/// update the system installed stands.
fn update_value(cx: &Ctx) -> &'static str {
    let (s, l) = (cx.state, cx.state.lang);
    if let Some(job) = s.download.as_ref().filter(|job| job.outcome.is_none()) {
        return l.pick(if job.waiting { texts::update::WAITING_NETWORK } else { texts::update::DOWNLOADING });
    }
    if s.newest().is_some_and(|r| cx.info.os_version.as_deref() != Some(r.version.as_str())) {
        return l.pick(texts::update::NEW_VERSION);
    }
    fmt::update_value(l, &s.update)
}

/// Preferences, opening with the stock「显示与亮度」theme previews.
pub fn settings(cx: &Ctx) -> Frame {
    if cx.state.upstream_ui() {
        settings_upstream(cx)
    } else {
        settings_madrid(cx)
    }
}

/// The upstream settings list: light/dark previews, brightness, vibration,
/// general, USB, decrypt, debugging and about, plus the entries to the
/// five-theme picker and the quick tools.
fn settings_upstream(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let themes = widgets::theme_picker(&mut c, t, f, l, top + t.m.dp(8.9));
    out.extend(hits(&themes.rows, &[
        Action::Theme(crate::theme::Kind::Classic),
        Action::Theme(crate::theme::Kind::Obsidian),
    ]));
    let now = theme_name(l, s.theme);
    let shown_tools = QuickTool::ALL.iter().filter(|tool| quick_tool_shown(s, **tool)).count();
    let tools_value = format!("{shown_tools}/{}", QuickTool::ALL.len());
    let appearance = widgets::list(&mut c, t, f, themes.bottom, &[
        Row::new(l.pick(texts::page::APPEARANCE)).trail(Trail::Value(&now)),
        Row::new(l.pick(texts::page::QUICK_TOOLS)).trail(Trail::Value(&tools_value)),
    ]);
    out.extend(hits(&appearance.rows, &[Action::Open(Screen::Theme), Action::Open(Screen::QuickTools)]));
    let mut y = widgets::section(&mut c, t, f, appearance.bottom, l.pick(texts::settings::BRIGHTNESS));
    let off = fmt::screen_off(l, SCREEN_OFF[s.screen_off]);
    let below = Row::new(l.pick(texts::page::SCREEN_TIMEOUT)).trail(Trail::Value(&off));
    let slider = widgets::slider_card(&mut c, t, f, y, Caption::Sun, l.pick(texts::settings::SCREEN_BRIGHTNESS), slider_place(s.brightness), Some(below));
    out.push(Hit { rect: slider.track, action: Action::Slider(Slider::Brightness) });
    if let Some(r) = slider.below {
        out.push(Hit { rect: r, action: Action::Open(Screen::ScreenOff) });
    }
    y = widgets::section(&mut c, t, f, slider.bottom, l.pick(texts::settings::VIBRATION));
    let below = Row::new(l.pick(texts::settings::TOUCH_VIBRATION)).trail(Trail::Switch(s.vibrate));
    let vibration = widgets::slider_card(&mut c, t, f, y, Caption::Vibrate, l.pick(texts::settings::VIBRATION_INTENSITY), s.vibration, Some(below));
    out.push(Hit { rect: vibration.track, action: Action::Slider(Slider::Vibration) });
    if let Some(r) = vibration.below {
        out.push(Hit { rect: r, action: Action::Toggle(Switch::Vibrate) });
    }
    y = widgets::section(&mut c, t, f, vibration.bottom, l.pick(texts::settings::GENERAL));
    let general = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::page::LANGUAGE)).icon(BLUE, Icon::Globe).trail(Trail::Value(l.name())),
        Row::new(l.pick(texts::page::TIME_ZONE)).icon(ORANGE, Icon::Clock).trail(Trail::Value(s.zone_name())),
    ]);
    out.extend(hits(&general.rows, &[Action::Open(Screen::Language), Action::Open(Screen::TimeZone)]));
    y = widgets::section(&mut c, t, f, general.bottom, "USB");
    let usb = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::settings::FILE_TRANSFER)).icon(BLUE, Icon::Usb).trail(Trail::Switch(s.file_transfer))]);
    out.extend(hits(&usb.rows, &[Action::Toggle(Switch::FileTransfer)]));
    y = widgets::footnote(&mut c, t, f, usb.bottom, l.pick(texts::settings::FILE_TRANSFER_NOTE));
    let adb = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(texts::settings::ADB)).icon(GREEN, Icon::Terminal).trail(Trail::Switch(s.adb))]);
    out.extend(hits(&adb.rows, &[Action::Toggle(Switch::Adb)]));
    y = widgets::footnote(&mut c, t, f, adb.bottom, l.pick(texts::settings::ADB_NOTE));
    y = widgets::section(&mut c, t, f, y, l.pick(texts::settings::DECRYPT_SECION));
    let keeping = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::settings::REMEMBER_LOCK)).icon(if s.remember_lock { BLUE } else { SLATE }, Icon::Lock).trail(Trail::Switch(s.remember_lock)),
    ]);
    out.extend(hits(&keeping.rows, &[Action::Toggle(Switch::RememberLock)]));
    y = widgets::footnote(&mut c, t, f, keeping.bottom, l.pick(texts::settings::REMEMBER_LOCK_NOTE));
    y = widgets::section(&mut c, t, f, y, l.pick(texts::settings::DEBUGGING));
    let debug = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::page::TERMINAL)).icon(SLATE, Icon::Terminal)]);
    out.extend(hits(&debug.rows, &[Action::Open(Screen::Terminal)]));
    y = widgets::section(&mut c, t, f, debug.bottom, l.pick(texts::settings::ABOUT));
    let mut rows = vec![Row::new(l.pick(texts::page::ABOUT)).trail(Trail::Value(VERSION))];
    let mut opens = vec![Action::Open(Screen::About)];
    if s.offers(Screen::SkywardUpdate) {
        let row = Row::new(l.pick(texts::page::SKYWARD_UPDATE));
        rows.push(match skyward_value(cx) {
            Some(value) => row.trail(Trail::Value(value)),
            None => row,
        });
        opens.push(Action::Open(Screen::SkywardUpdate));
    }
    let about = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&about.rows, &opens));
    Frame::new(t, fit(c, t, about.bottom), out, l.pick(texts::page::SETTINGS), top)
}

/// The madrid settings list, used by the four themes after the upstream one.
fn settings_madrid(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let now = theme_name(l, s.theme);
    let top = widgets::section_first(&mut c, t, f, top, l.pick(texts::settings::INTERFACE));
    let shown_tools = QuickTool::ALL.iter().filter(|tool| quick_tool_shown(s, **tool)).count();
    let tools_value = format!("{shown_tools}/{}", QuickTool::ALL.len());
    let themes = widgets::list(
        &mut c,
        t,
        f,
        top,
        &[
            Row::new(l.pick(texts::page::APPEARANCE)).trail(Trail::Value(&now)),
            Row::new(l.pick(texts::page::QUICK_TOOLS)).trail(Trail::Value(&tools_value)),
        ],
    );
    out.extend(hits(&themes.rows, &[Action::Open(Screen::Theme), Action::Open(Screen::QuickTools)]));
    let mut y = widgets::section(&mut c, t, f, themes.bottom, l.pick(texts::settings::BRIGHTNESS));
    let off = fmt::screen_off(l, SCREEN_OFF[s.screen_off]);
    let below = Row::new(l.pick(texts::page::SCREEN_TIMEOUT)).trail(Trail::Value(&off));
    let slider = widgets::slider_card(&mut c, t, f, y, Caption::Sun, l.pick(texts::settings::SCREEN_BRIGHTNESS), slider_place(s.brightness), Some(below));
    out.push(Hit { rect: slider.track, action: Action::Slider(Slider::Brightness) });
    if let Some(r) = slider.below {
        out.push(Hit { rect: r, action: Action::Open(Screen::ScreenOff) });
    }
    y = widgets::section(&mut c, t, f, slider.bottom, l.pick(texts::settings::VIBRATION));
    let below = Row::new(l.pick(texts::settings::TOUCH_VIBRATION)).trail(Trail::Switch(s.vibrate));
    let vibration = widgets::slider_card(&mut c, t, f, y, Caption::Vibrate, l.pick(texts::settings::VIBRATION_INTENSITY), s.vibration, Some(below));
    out.push(Hit { rect: vibration.track, action: Action::Slider(Slider::Vibration) });
    if let Some(r) = vibration.below {
        out.push(Hit { rect: r, action: Action::Toggle(Switch::Vibrate) });
    }
    y = widgets::section(&mut c, t, f, vibration.bottom, l.pick(texts::settings::GENERAL));
    let general = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::page::LANGUAGE)).trail(Trail::Value(l.name())),
        Row::new(l.pick(texts::page::TIME_ZONE)).trail(Trail::Value(s.zone_name())),
        Row::new(l.pick(texts::local::TIME_FORMAT)).trail(Trail::Value(fmt::hour12_name(l, s.hour12))),
        Row::new(l.pick(texts::local::ALWAYS_ON_DATE)).trail(Trail::Value(fmt::aod_date_name(l, s.aod_date))),
        Row::new(l.pick(texts::local::FILE_SORTING)).trail(Trail::Value(fmt::sort_name(l, s.sort))),
        Row::new(l.pick(texts::local::SINGLE_TAP_AOD)).trail(Trail::Switch(s.aod_tap)),
        Row::new(l.pick(texts::local::DOUBLE_TAP_WAKE)).trail(Trail::Switch(s.wake_tap)),
    ]);
    out.extend(hits(
        &general.rows,
        &[
            Action::Open(Screen::Language),
            Action::Open(Screen::TimeZone),
            Action::Open(Screen::TimeFormat),
            Action::Open(Screen::AodDate),
            Action::Open(Screen::FileSort),
            Action::Toggle(Switch::AodTap),
            Action::Toggle(Switch::WakeTap),
        ],
    ));
    y = widgets::section(&mut c, t, f, general.bottom, "USB");
    let serve_note = if !s.file_serve {
        None
    } else if !s.data.storage_open() {
        Some(l.pick(texts::decrypt::NEEDED))
    } else if !s.online() {
        Some(l.pick(texts::update::WLAN_FIRST))
    } else {
        s.file_serve_url.as_deref()
    };
    let serve = Row::new(l.pick(texts::local::WIRELESS_TRANSFER)).trail(Trail::Switch(s.file_serve));
    let serve = match serve_note {
        Some(note) => serve.subtitle(note),
        None => serve,
    };
    let usb = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[
            Row::new(l.pick(texts::settings::FILE_TRANSFER)).trail(Trail::Switch(s.file_transfer)),
            serve,
        ],
    );
    out.extend(hits(&usb.rows, &[Action::Toggle(Switch::FileTransfer), Action::Toggle(Switch::FileServe)]));
    y = widgets::footnote(&mut c, t, f, usb.bottom, l.pick(texts::settings::FILE_TRANSFER_NOTE));
    let note = l.pick(texts::local::WIRELESS_NOTE);
    y = widgets::footnote(&mut c, t, f, y, note);
    let adb = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(texts::settings::ADB)).icon(GREEN, Icon::Terminal).trail(Trail::Switch(s.adb))]);
    out.extend(hits(&adb.rows, &[Action::Toggle(Switch::Adb)]));
    y = widgets::footnote(&mut c, t, f, adb.bottom, l.pick(texts::settings::ADB_NOTE));
    // Keeping the screen lock is turned on at the decrypt page, where what it
    // puts at risk is said before it is turned on; it is turned off here too,
    // so that it can be stopped without going back into that page.
    y = widgets::section(&mut c, t, f, y, l.pick(texts::settings::DECRYPT_SECION));
    let keeping = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[Row::new(l.pick(texts::settings::REMEMBER_LOCK)).icon(if s.remember_lock { BLUE } else { SLATE }, Icon::Lock).trail(Trail::Switch(s.remember_lock))],
    );
    out.extend(hits(&keeping.rows, &[Action::Toggle(Switch::RememberLock)]));
    y = widgets::footnote(&mut c, t, f, keeping.bottom, l.pick(texts::settings::REMEMBER_LOCK_NOTE));
    y = widgets::section(&mut c, t, f, y, l.pick(texts::settings::DEBUGGING));
    let debug = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[
            Row::new(l.pick(texts::page::TERMINAL)),
            Row::new(l.pick(texts::local::AVB_CHECKS)),
        ],
    );
    out.extend(hits(&debug.rows, &[Action::Open(Screen::Terminal), Action::Open(Screen::Avb)]));
    y = widgets::section(&mut c, t, f, debug.bottom, l.pick(texts::settings::ABOUT));
    let mut rows = vec![
        Row::new(l.pick(texts::page::ABOUT)).trail(Trail::Value(VERSION)),
        Row::new(l.pick(texts::page::LICENSE)),
        Row::new(l.pick(texts::page::LOGS)),
    ];
    let mut opens = vec![Action::Open(Screen::About), Action::Open(Screen::License), Action::Open(Screen::Logs)];
    if s.offers(Screen::SkywardUpdate) {
        let row = Row::new(l.pick(texts::page::SKYWARD_UPDATE));
        rows.push(match skyward_value(cx) {
            Some(value) => row.trail(Trail::Value(value)),
            None => row,
        });
        opens.push(Action::Open(Screen::SkywardUpdate));
    }
    let about = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&about.rows, &opens));
    Frame::new(t, fit(c, t, about.bottom), out, l.pick(texts::page::SETTINGS), top)
}

/// What the settings page says beside its Skyward update entry: an update
/// under way, or a newer release found.
fn skyward_value(cx: &Ctx) -> Option<&'static str> {
    let (s, l) = (cx.state, cx.state.lang);
    if s.updating_skyward() {
        return Some(l.pick(texts::skyward_update::UPDATING));
    }
    match (s.skyward_newest(), &s.skyward_job) {
        (_, Some(SkywardJob { outcome: Some(SkywardEnd::Updated(_)), .. })) => Some(l.pick(texts::skyward_update::UPDATED)),
        (Some(n), _) if n.newer && n.build.is_some() => Some(l.pick(texts::update::NEW_VERSION)),
        _ => None,
    }
}

/// How long the screen stays on with nothing touched, opened from the
/// settings.
/// What the charger gives, and how fast the phone is let to charge.
pub fn charge(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let ch = s.charging.as_ref();
    let b = cx.info.battery.as_ref();

    let now = match ch.and_then(|c| c.now) {
        Some(tenths) => format!("{}.{} W", tenths / 10, tenths % 10),
        None if b.is_some_and(|b| b.charging()) => "读取中".to_string(),
        None => "未接充电器".to_string(),
    };
    let most = match ch.and_then(|c| c.most) {
        Some(tenths) => format!("{}.{} W", tenths / 10, tenths % 10),
        None => "—".to_string(),
    };
    let y = widgets::section_first(&mut c, t, f, top, "现在");
    let rows = [Row::new(&now).icon(BLUE, Icon::Battery).trail(Trail::Value(&most))];
    let list = widgets::list(&mut c, t, f, y, &rows);
    let mut y = list.bottom;

    let steps: [(crate::app::ChargeMode, &str, &str); 3] = [
        (crate::app::ChargeMode::Plain, "默认", "不启动充电服务，内核把电流限在 5W+。"),
        (crate::app::ChargeMode::Fast, "快充", "启动小米充电服务，内核被告知电池通过认证，10W+。"),
        (crate::app::ChargeMode::Fastest, "超快充", "再启动小米认证进程，充电器校验后可升到 PPS 档，40W+。"),
    ];
    y = widgets::section(&mut c, t, f, y + t.m.card_gap, "充电档位");
    let mode_rows: Vec<Row> = steps
        .iter()
        .map(|(mode, name, detail)| Row::new(*name).subtitle(*detail).trail(Trail::Check(s.charge_mode == *mode)))
        .collect();
    let modes = widgets::list(&mut c, t, f, y, &mode_rows);
    for (i, (mode, _, _)) in steps.iter().enumerate() {
        out.push(Hit { rect: modes.rows[i], action: Action::Toggle(super::app::Switch::ChargeStep(*mode)) });
    }
    y = modes.bottom;
    y = widgets::footnote(&mut c, t, f, y + t.m.dp(8.0), "档位在下次开机时生效：它决定 recovery 启动哪些小米服务，而这些服务只在启动时决定一次。");

    let mut charger: Vec<(&str, String)> = Vec::new();
    if let Some(protocol) = ch.and_then(|c| c.protocol.as_ref()) {
        charger.push(("协议", protocol.clone()));
    }
    if let Some(rated) = ch.and_then(|c| c.rated) {
        charger.push(("充电器标称", format!("{rated} W")));
    }
    if let Some(uv) = ch.and_then(|c| c.volts) {
        charger.push(("输入电压", fmt::volts(uv)));
    }
    if !charger.is_empty() {
        y = widgets::section(&mut c, t, f, y + t.m.card_gap, "充电器");
        y = widgets::info_card(&mut c, t, f, y, &charger);
    }
    y = widgets::footnote(&mut c, t, f, y + t.m.dp(10.0), "档位只决定 recovery 启动哪些小米服务；能到多少功率仍由充电器与内核协商，并不保证达到某个数值。");
    Frame::new(t, fit(c, t, y), out, "充电设置", top)
}

pub fn theme(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let kinds = crate::theme::Kind::ALL;
    let gap = m.dp(12.0);
    let w = (m.w as f32 - m.margin * 2.0 - gap) / 2.0;
    let h = m.dp(140.0);
    for (i, kind) in kinds.iter().enumerate() {
        let x = m.margin + (i % 2) as f32 * (w + gap);
        let y = top + (i / 2) as f32 * (h + gap);
        let mut pal = *kind.palette();
        if let Some(color) = s.accent.color(kind.dark()) {
            pal.accent = color;
        }
        c.fill_round_rect(x, y, w, h, m.dp(22.0), pal.card);
        // A page in miniature: the ground, a card, a heading and a switch.
        let (px, py) = (x + m.dp(10.0), y + m.dp(10.0));
        let (pw, ph) = (w - m.dp(20.0), m.dp(64.0));
        c.fill_round_rect(px, py, pw, ph, m.dp(12.0), pal.bg);
        if *kind == crate::theme::Kind::Classic {
            // Upstream home in miniature: title, search bar, device card and
            // grouped list rows.
            c.fill_round_rect(px + m.dp(9.0), py + m.dp(7.0), pw * 0.34, m.dp(5.5), m.dp(2.5), pal.text);
            c.fill_round_rect(px + m.dp(9.0), py + m.dp(16.0), pw - m.dp(18.0), m.dp(7.0), m.dp(3.5), pal.search);
            let (kx, ky) = (px + m.dp(9.0), py + m.dp(27.0));
            let (kw, kh) = (pw - m.dp(18.0), m.dp(16.0));
            c.fill_round_rect(kx, ky, kw, kh, m.dp(6.0), pal.card);
            c.fill_circle(kx + m.dp(8.0), ky + m.dp(8.0), m.dp(4.0), pal.avatar);
            c.fill_round_rect(kx + m.dp(15.0), ky + m.dp(5.0), kw * 0.42, m.dp(3.0), m.dp(1.5), pal.text);
            c.fill_round_rect(kx + m.dp(15.0), ky + m.dp(10.0), kw * 0.28, m.dp(2.5), m.dp(1.25), pal.subtitle);
            c.fill_round_rect(kx, ky + kh + m.dp(3.0), kw, m.dp(13.0), m.dp(5.0), pal.card);
            c.fill_round_rect(kx + m.dp(7.0), ky + kh + m.dp(8.0), kw * 0.45, m.dp(3.0), m.dp(1.5), pal.subtitle);
        } else {
            c.fill_round_rect(px + m.dp(9.0), py + m.dp(10.0), pw * 0.42, m.dp(5.0), m.dp(2.5), pal.text);
            c.fill_round_rect(px + m.dp(9.0), py + m.dp(19.0), pw * 0.28, m.dp(4.0), m.dp(2.0), pal.subtitle);
            let (kx, ky) = (px + m.dp(9.0), py + m.dp(29.0));
            let (kw, kh) = (pw - m.dp(18.0), m.dp(27.0));
            c.fill_round_rect(kx, ky, kw, kh, m.dp(8.0), pal.card);
            c.fill_round_rect(kx + m.dp(7.0), ky + m.dp(8.0), kw * 0.42, m.dp(4.0), m.dp(2.0), pal.text);
            c.fill_round_rect(kx + m.dp(7.0), ky + m.dp(15.0), kw * 0.27, m.dp(3.5), m.dp(1.75), pal.subtitle);
            let tw = m.dp(18.0);
            let th = m.dp(9.0);
            let tx = kx + kw - m.dp(7.0) - tw;
            let ty = ky + kh / 2.0 - th / 2.0;
            c.fill_round_rect(tx, ty, tw, th, th / 2.0, pal.accent);
            c.fill_circle(tx + tw - th / 2.0, ty + th / 2.0, th / 2.0 - m.dp(1.2), pal.bg);
        }
        let name = theme_name(l, *kind);
        c.text_top(&f.heading, name, x + m.dp(14.0), y + m.dp(82.0), m.row_title_px, pal.text, Some(w - m.dp(28.0)));
        let note = match kind {
            crate::theme::Kind::Classic => texts::theme::ORIGINAL_NOTE,
            crate::theme::Kind::Obsidian => texts::theme::OBSIDIAN_NOTE,
            crate::theme::Kind::Graphite => texts::theme::GRAPHITE_NOTE,
            crate::theme::Kind::Midnight => texts::theme::MIDNIGHT_NOTE,
            crate::theme::Kind::Dawn => texts::theme::DAWN_NOTE,
        };
        c.text_top(&f.body, l.pick(note), x + m.dp(14.0), y + m.dp(104.0), m.sub_px, pal.subtitle, Some(w - m.dp(28.0)));
        if s.theme == *kind {
            c.stroke_round_rect(x + m.dp(1.0), y + m.dp(1.0), w - m.dp(2.0), h - m.dp(2.0), m.dp(21.0), m.dp(2.0), pal.accent);
        }
        // The one the recovery starts in, marked so it is found at once.
        if *kind == crate::theme::Kind::default() {
            let badge = l.pick(texts::theme::DEFAULT);
            let bpx = m.dp(8.0);
            let bw = c.text_width(&f.body, badge, bpx) + m.dp(14.0);
            let bh = m.dp(18.0);
            let bx = x + w - m.dp(12.0) - bw;
            let by = y + m.dp(84.0);
            c.fill_round_rect(bx, by, bw, bh, bh / 2.0, pal.accent);
            c.text_vc(&f.body, badge, bx + m.dp(7.0), by + bh / 2.0, bpx, pal.bg, None);
        }
        out.push(Hit { rect: Rect::new(x, y, w, h), action: Action::Theme(*kind) });
    }
    let rows = kinds.len().div_ceil(2);
    let grid_bottom = top + rows as f32 * (h + gap) - gap;

    // The colours the accent can take, in place of the theme's own.
    let label = widgets::section(&mut c, t, f, grid_bottom + m.dp(18.0), l.pick(texts::theme::ACCENT));
    let card_h = m.dp(74.0);
    c.fill_round_rect(m.margin, label, m.w as f32 - m.margin * 2.0, card_h, m.card_radius, t.pal.card);
    let accents = crate::theme::Accent::ALL;
    let d = m.dp(34.0);
    let n = (accents.len() - 1) as f32;
    let span = m.w as f32 - m.margin * 2.0 - m.inner * 2.0 - d;
    let step = span / n;
    let cy = label + card_h / 2.0;
    for (i, accent) in accents.iter().skip(1).enumerate() {
        let ax = m.margin + m.inner + i as f32 * step + d / 2.0;
        let color = accent.color(t.dark).unwrap_or(t.pal.accent);
        c.fill_circle(ax, cy, d / 2.0, color);
        if s.accent == *accent {
            c.stroke_circle(ax, cy, d / 2.0 + m.dp(4.0), m.dp(2.0), t.pal.text);
        }
        let hit = m.dp(19.0);
        out.push(Hit { rect: Rect::new(ax - hit, cy - hit, hit * 2.0, hit * 2.0), action: Action::Accent(*accent) });
    }
    let y = widgets::footnote(&mut c, t, f, label + card_h, l.pick(texts::theme::ACCENT_NOTE));
    let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::theme::NOTE));
    let wall = match s.wallpaper {
        1 => texts::wallpaper::RIDGE,
        2 => texts::wallpaper::ORBIT,
        3 => texts::wallpaper::DOTS,
        _ => texts::wallpaper::NONE,
    };
    let wp = widgets::list(&mut c, t, f, y + m.dp(8.0), &[
        Row::new(l.pick(texts::page::WALLPAPER)).trail(Trail::Value(l.pick(wall))),
    ]);
    out.extend(hits(&wp.rows, &[Action::Open(Screen::Wallpaper)]));
    let follow = widgets::list(&mut c, t, f, wp.bottom + m.dp(8.0), &[
        Row::new(l.pick(texts::theme::FOLLOW))
            .subtitle(l.pick(texts::theme::FOLLOW_NOTE))
            .trail(Trail::Switch(s.follow_system)),
        Row::new(l.pick(texts::theme::NIGHT))
            .subtitle(l.pick(texts::theme::NIGHT_NOTE))
            .trail(Trail::Switch(s.night_theme)),
    ]);
    out.extend(hits(
        &follow.rows,
        &[Action::Toggle(Switch::FollowSystem), Action::Toggle(Switch::NightTheme)],
    ));
    // One tap back to the theme the recovery starts in, its own accent with it.
    let reset = widgets::list(
        &mut c,
        t,
        f,
        follow.bottom + m.dp(8.0),
        &[Row::new(l.pick(texts::theme::RESET)).trail(Trail::Arrow)],
    );
    out.extend(hits(&reset.rows, &[Action::Theme(crate::theme::Kind::default())]));
    Frame::new(t, fit(c, t, reset.bottom), out, l.pick(texts::page::APPEARANCE), top)
}

/// Whether `tool` is offered by this phone and not turned off in the
/// settings, so it shows on the home page's card.
pub fn quick_tool_shown(s: &State, tool: QuickTool) -> bool {
    let offered = match tool {
        QuickTool::Wlan => s.wlan.is_some(),
        _ => s.offers(tool.screen()),
    };
    offered && !s.tools_hidden.iter().any(|hidden| hidden == tool.name())
}

/// What a quick tool is called in `l`.
fn quick_tool_title(tool: QuickTool, l: Lang) -> &'static str {
    l.pick(match tool {
        QuickTool::Wlan => texts::page::WLAN,
        QuickTool::DualBoot => texts::page::DUAL_BOOT,
        QuickTool::Mount => texts::page::MOUNT,
        QuickTool::Decrypt => texts::page::DECRYPT,
        QuickTool::Install => texts::page::INSTALL,
        QuickTool::Backup => texts::page::BACKUP,
        QuickTool::Restore => texts::page::RESTORE,
        QuickTool::Reboot => texts::page::REBOOT,
        QuickTool::Charge => texts::page::CHARGE,
        QuickTool::Wipe => texts::page::WIPE,
        QuickTool::Files => texts::page::FILES,
        QuickTool::Modules => texts::page::MODULES,
        QuickTool::DataApps => texts::dataapps::TITLE,
        QuickTool::Terminal => texts::page::TERMINAL,
        QuickTool::Relabel => texts::page::RELABEL,
        QuickTool::Filesystems => texts::page::FILESYSTEMS,
        QuickTool::Logs => texts::page::LOGS,
        QuickTool::Output => texts::local::OUTPUT_TITLE,
        QuickTool::Root => texts::root::TITLE,
        QuickTool::Update => texts::page::UPDATE,
        QuickTool::Theme => texts::page::APPEARANCE,
        QuickTool::Advanced => texts::page::ADVANCED,
        QuickTool::Settings => texts::page::SETTINGS,
        QuickTool::About => texts::page::ABOUT,
    })
}

/// The colour and mark a quick tool's row carries.
fn quick_tool_mark(tool: QuickTool) -> (Rgba, Icon) {
    match tool {
        QuickTool::Wlan => (BLUE, Icon::Wlan),
        QuickTool::DualBoot => (PURPLE, Icon::Systems),
        QuickTool::Mount => (SLATE, Icon::Mount),
        QuickTool::Decrypt => (ORANGE, Icon::Lock),
        QuickTool::Install => (BLUE, Icon::Install),
        QuickTool::Backup => (BLUE, Icon::Backup),
        QuickTool::Restore => (GREEN, Icon::Restore),
        QuickTool::Reboot => (ORANGE, Icon::Power),
        QuickTool::Charge => (GREEN, Icon::Battery),
        QuickTool::Wipe => (RED, Icon::Wipe),
        QuickTool::Files => (BLUE, Icon::Folder),
        QuickTool::Modules => (BLUE, Icon::Layers),
        QuickTool::DataApps => (GREEN, Icon::Install),
        QuickTool::Terminal => (SLATE, Icon::Terminal),
        QuickTool::Relabel => (PURPLE, Icon::Shield),
        QuickTool::Filesystems => (RED, Icon::Mount),
        QuickTool::Logs => (ORANGE, Icon::Log),
        QuickTool::Output => (SLATE, Icon::Terminal),
        QuickTool::Root => (RED, Icon::Shield),
        QuickTool::Update => (GREEN, Icon::Layers),
        QuickTool::Theme => (PURPLE, Icon::Moon),
        QuickTool::Advanced => (SLATE, Icon::More),
        QuickTool::Settings => (SLATE, Icon::Gear),
        QuickTool::About => (BLUE, Icon::Phone),
    }
}

/// The quick tools of the home page, each turned on or off, in the order
/// the settings keep and dragged into place by the grip beside each switch.
pub fn quick_tools_page(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let order = QuickTool::ordered(s);
    let rows: Vec<Row> = order
        .iter()
        .map(|&tool| {
            let hidden = s.tools_hidden.iter().any(|name| name == tool.name());
            let (color, icon) = quick_tool_mark(tool);
            Row::new(quick_tool_title(tool, l)).icon(color, icon).trail(Trail::Switch(!hidden))
        })
        .collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let mut out = Vec::new();
    let m = &t.m;
    let right = m.w as f32 - m.margin;
    let switch_left = right - m.inner - m.switch_w;
    let (grip_w, stroke) = (m.dp(9.0), m.dp(1.6));
    let grip_x = switch_left - m.dp(16.0);
    let hit_w = m.dp(24.0);
    for (&tool, &rect) in order.iter().zip(&list.rows) {
        let cy = rect.y + rect.h / 2.0;
        let hit_h = m.dp(40.0).min(rect.h);
        // The switch keeps its tap; the grip left of it starts a drag.
        out.push(Hit {
            rect: Rect::new(switch_left - m.dp(2.0), rect.y, m.switch_w + m.dp(4.0), rect.h),
            action: Action::Toggle(Switch::QuickTool(tool)),
        });
        for k in -1..=1 {
            let gy = cy + k as f32 * m.dp(3.2);
            c.line(grip_x - grip_w / 2.0, gy, grip_x + grip_w / 2.0, gy, stroke, t.pal.updown);
        }
        out.push(Hit {
            rect: Rect::new(grip_x - hit_w / 2.0, cy - hit_h / 2.0, hit_w, hit_h),
            action: Action::DragTool(tool),
        });
    }
    let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::quick_tools::ORDER_NOTE));
    let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::quick_tools::NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::page::QUICK_TOOLS), top)
}

/// What a theme is called in `l`.
fn theme_name(l: Lang, kind: crate::theme::Kind) -> &'static str {
    l.pick(match kind {
        crate::theme::Kind::Classic => texts::theme::ORIGINAL,
        crate::theme::Kind::Obsidian => texts::theme::OBSIDIAN,
        crate::theme::Kind::Graphite => texts::theme::GRAPHITE,
        crate::theme::Kind::Midnight => texts::theme::MIDNIGHT,
        crate::theme::Kind::Dawn => texts::theme::DAWN,
    })
}

pub fn screen_off(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let labels = SCREEN_OFF.map(|ms| fmt::screen_off(l, ms));
    let rows: Vec<Row> = labels.iter().enumerate().map(|(k, label)| Row::new(label).trail(Trail::Check(s.screen_off == k))).collect();
    let times = widgets::list(&mut c, t, f, top, &rows);
    let picks: Vec<Action> = (0..SCREEN_OFF.len()).map(Action::ScreenOff).collect();
    let y = widgets::footnote(&mut c, t, f, times.bottom, l.pick(texts::screen_off::NOTE));
    if SCREEN_OFF[s.screen_off].is_none() {
        widgets::footnote(&mut c, t, f, y, l.pick(texts::screen_off::STAYS_ON));
    }
    Frame::new(t, c, hits(&times.rows, &picks), l.pick(texts::page::SCREEN_TIMEOUT), top)
}

/// The clock told in twelve hours or twenty-four, for the status bar and
/// the charging screen alike.
pub fn time_format(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let rows = [
        Row::new(l.pick(texts::local::HOUR24)).trail(Trail::Check(!s.hour12)),
        Row::new(l.pick(texts::local::HOUR12)).trail(Trail::Check(s.hour12)),
    ];
    let list = widgets::list(&mut c, t, f, top, &rows);
    let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::local::TIME_FORMAT_NOTE));
    let picks = [Action::Hour12(false), Action::Hour12(true)];
    Frame::new(t, fit(c, t, y), hits(&list.rows, &picks), l.pick(texts::local::TIME_FORMAT), top)
}

/// The date the charging screen shows, with the lunar date or without.
pub fn aod_date_page(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let rows: Vec<Row> = (0..AOD_DATES.len()).map(|k| Row::new(fmt::aod_date_name(l, k)).trail(Trail::Check(s.aod_date == k))).collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let note = l.pick(texts::local::AOD_DATE_NOTE);
    let y = widgets::footnote(&mut c, t, f, list.bottom, note);
    let picks: Vec<Action> = (0..AOD_DATES.len()).map(Action::AodDate).collect();
    Frame::new(t, fit(c, t, y), hits(&list.rows, &picks), l.pick(texts::local::ALWAYS_ON_DATE), top)
}

/// How the file manager orders the entries of a folder.
pub fn file_sort_page(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let rows: Vec<Row> = SORT_KEYS.iter().map(|&k| Row::new(fmt::sort_name(l, k)).trail(Trail::Check(s.sort == k))).collect();
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::local::SORT_BY));
    let list = widgets::list(&mut c, t, f, y, &rows);
    let picks: Vec<Action> = (0..SORT_KEYS.len()).map(Action::SortKey).collect();
    out.extend(hits(&list.rows, &picks));
    let y = widgets::section(&mut c, t, f, list.bottom, l.pick(texts::local::SORT_ORDER));
    let order = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[
            Row::new(l.pick(texts::files::SORT_ASC)).trail(Trail::Check(!s.sort_desc)),
            Row::new(l.pick(texts::files::SORT_DESC)).trail(Trail::Check(s.sort_desc)),
        ],
    );
    out.extend(hits(&order.rows, &[Action::SortOrder(false), Action::SortOrder(true)]));
    let y = widgets::footnote(&mut c, t, f, order.bottom, l.pick(texts::local::SORT_NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::local::FILE_SORTING), top)
}

/// The vbmeta flags of the slot: dm-verity, the bootloader's verification,
/// and the swipe that writes them to both slots.
pub fn avb_page(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let status = match &s.avb {
        None => l.pick(texts::local::AVB_READING).to_string(),
        Some(Err(e)) => format!("{}: {e}", l.pick(texts::local::AVB_READ_FAILED)),
        Some(Ok(st)) => format!(
            "{}  ·  {}  ·  verity {}  verification {}",
            st.partition,
            if st.unlocked { l.pick(texts::local::AVB_UNLOCKED) } else { l.pick(texts::local::AVB_LOCKED) },
            if st.verity { l.pick(texts::local::AVB_ON) } else { l.pick(texts::local::AVB_OFF) },
            if st.verification { l.pick(texts::local::AVB_ON) } else { l.pick(texts::local::AVB_OFF) }
        ),
    };
    let facts = widgets::list(&mut c, t, f, top, &[Row::new(status.as_str()).trail(Trail::None)]);
    let mut y = facts.bottom + t.m.dp(10.0);
    if matches!(s.avb.as_ref(), Some(Ok(_))) {
        let verity = if s.avb_writable {
            Trail::Switch(s.avb_verity)
        } else {
            Trail::Value(l.pick(if s.avb_verity { texts::local::AVB_ON } else { texts::local::AVB_OFF }))
        };
        let verification = if s.avb_writable && s.avb_verification_writable {
            Trail::Switch(s.avb_verification)
        } else {
            Trail::Value(l.pick(if s.avb_verification { texts::local::AVB_ON } else { texts::local::AVB_OFF }))
        };
        let rows = [Row::new("dm-verity").trail(verity), Row::new(l.pick(texts::local::AVB_BOOT_VERIFICATION)).trail(verification)];
        let switches = widgets::list(&mut c, t, f, y, &rows);
        let mut actions = Vec::new();
        if s.avb_writable {
            actions.push(Action::Toggle(Switch::AvbVerity));
        }
        if s.avb_writable && s.avb_verification_writable {
            actions.push(Action::Toggle(Switch::AvbVerification));
        }
        out.extend(hits(&switches.rows, &actions));
        y = switches.bottom;
    }
    if let Some(Ok(st)) = &s.avb
        && (s.avb_verity != st.verity || s.avb_verification != st.verification)
    {
        let (label, danger) = confirm_label(Confirm::Avb, s);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::Avb) });
        y = track.y + track.h;
    }
    if let Some(said) = &s.avb_notice {
        let note = widgets::footnote(&mut c, t, f, y, said);
        y = note;
    }
    let note = l.pick(if !s.avb_writable {
        texts::local::AVB_UNSUPPORTED
    } else if !s.avb_verification_writable {
        texts::local::AVB_VERITY_ONLY
    } else {
        texts::local::AVB_NOTE
    });
    let y = widgets::footnote(&mut c, t, f, y, note);
    Frame::new(t, fit(c, t, y), out, "AVB", top)
}

/// The KMI KernelSU writes: one row each, the kernel's own picked first.
pub fn kernel_su_kmi(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let status = match &s.kernel_su {
        Some(Ok(status)) => status,
        Some(Err(why)) => {
            let mut row = Row::new(l.pick(texts::kernel_su::NOT_READ));
            row.sub = Some(why.as_str());
            let list = widgets::list(&mut c, t, f, top, &[row]);
            return Frame::new(t, fit(c, t, list.bottom), Vec::new(), l.pick(texts::kernel_su::KMI), top);
        }
        None => {
            let y = widgets::footnote(&mut c, t, f, top, l.pick(texts::kernel_su::READING));
            return Frame::new(t, fit(c, t, y), Vec::new(), l.pick(texts::kernel_su::KMI), top);
        }
    };
    let chosen = s.kernel_su_kmi.or(status.default).unwrap_or(0);
    let labels: Vec<String> = status.kmis.iter().map(|k| format!("Android {} · {}", k.android, k.kernel)).collect();
    let rows: Vec<Row> = labels
        .iter()
        .zip(&status.kmis)
        .enumerate()
        .map(|(at, (label, kmi))| Row::new(label).icon(BLUE, Icon::Layers).subtitle(&kmi.target).trail(Trail::Check(at == chosen)))
        .collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let out = hits(&list.rows, &(0..status.kmis.len()).map(Action::KernelSuKmi).collect::<Vec<_>>());
    let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::kernel_su::NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::kernel_su::KMI), top)
}

/// KernelSU's kernel module: the one its KMI carries, or a `kernelsu.ko`
/// chosen from internal storage or a USB drive.
pub fn kernel_su_module(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let current = s.kernel_su_ko.as_deref().unwrap_or_else(|| l.pick(texts::kernel_su::BUILT_IN));
    let facts = [(l.pick(texts::kernel_su::LOCAL_MODULE), current.to_string())];
    let mut y = widgets::info_card(&mut c, t, f, top, &facts);
    y += t.m.dp(10.0);
    let usb = match &s.usb_drive {
        Some(UsbDrive::Shown) => texts::install::CHOOSE_ON_USB_DRIVE,
        Some(UsbDrive::Unreadable(_)) => texts::usb_drive::UNREADABLE,
        None => texts::usb_drive::WANTED,
    };
    // Internal storage opens with the data partition, which the decrypt
    // page opens or tells why it does not.
    let (storage, storage_action) = if s.data.storage_open() {
        (texts::kernel_su::CHOOSE_KO, Action::Open(Screen::ChooseKo(Place::Storage)))
    } else if s.data == Data::Erased {
        (texts::data::ERASED, Action::Open(Screen::Decrypt))
    } else {
        (texts::decrypt::NEEDED, Action::Open(Screen::Decrypt))
    };
    let rows = [
        Row::new(place_name(l, Place::Storage)).icon(BLUE, Icon::Phone).subtitle(l.pick(storage)),
        Row::new(place_name(l, Place::UsbDrive)).icon(PURPLE, Icon::UsbDrive).subtitle(l.pick(usb)),
        Row::new(l.pick(texts::kernel_su::BUILT_IN)).icon(BLUE, Icon::Layers).trail(Trail::Check(s.kernel_su_ko.is_none())),
    ];
    let list = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&list.rows, &[
        storage_action,
        Action::Open(Screen::ChooseKo(Place::UsbDrive)),
        Action::KernelSuModuleBuiltIn,
    ]));
    let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::kernel_su::KO_NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::kernel_su::LOCAL_MODULE), top)
}

/// KernelSU's payloads: the KMI the kernel picks first, any other the user
/// chooses, and the swipe that writes the chosen one into the current slot.
pub fn kernel_su(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let status = match &s.kernel_su {
        None => {
            let y = widgets::footnote(&mut c, t, f, top, l.pick(texts::kernel_su::READING));
            return Frame::new(t, fit(c, t, y), out, l.pick(texts::kernel_su::TITLE), top);
        }
        Some(Err(why)) => {
            let mut row = Row::new(l.pick(texts::kernel_su::NOT_READ));
            row.sub = Some(why.as_str());
            let list = widgets::list(&mut c, t, f, top, &[row]);
            return Frame::new(t, fit(c, t, list.bottom), out, l.pick(texts::kernel_su::TITLE), top);
        }
        Some(Ok(status)) => status,
    };
    let chosen = s.kernel_su_kmi.or(status.default).unwrap_or(0);
    let picked = status.kmis.get(chosen);
    let state = l.pick(if status.installed { texts::kernel_su::INSTALLED } else { texts::kernel_su::NOT_INSTALLED }).to_string();
    let facts = [
        (l.pick(texts::kernel_su::STATUS), state),
        (l.pick(texts::fonts::VERSION), status.version.clone().unwrap_or_else(|| l.pick(texts::kernel_su::NONE).to_string())),
        (l.pick(texts::kernel_su::TARGET), picked.map(|k| k.target.clone()).unwrap_or_default()),
    ];
    let mut y = widgets::info_card(&mut c, t, f, top, &facts);
    y += t.m.dp(10.0);
    let kmi_value = picked.map(|k| k.id.clone()).unwrap_or_else(|| l.pick(texts::kernel_su::NONE).to_string());
    let kmi = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[Row::new(l.pick(texts::kernel_su::KMI)).icon(BLUE, Icon::Layers).trail(Trail::Value(&kmi_value))],
    );
    out.extend(hits(&kmi.rows, &[Action::Open(Screen::KernelSuKmi)]));
    y = kmi.bottom + t.m.card_gap;
    let module_value = s
        .kernel_su_ko
        .as_deref()
        .and_then(|path| Path::new(path).file_name().map(|name| name.to_string_lossy().into_owned()))
        .unwrap_or_else(|| l.pick(texts::kernel_su::BUILT_IN).to_string());
    let module = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[Row::new(l.pick(texts::kernel_su::LOCAL_MODULE)).icon(BLUE, Icon::Layers).trail(Trail::Value(&module_value))],
    );
    out.extend(hits(&module.rows, &[Action::Open(Screen::KernelSuModule)]));
    y = module.bottom + t.m.card_gap;

    if let Some(job) = &s.kernel_su_job {
        let (title, detail, done) = match &job.outcome {
            None => (l.pick(texts::kernel_su::WORKING), picked.map(|k| format!("{} · {}", k.id, k.target)).unwrap_or_default(), None),
            Some(KernelSuEnd::Failed(_)) => (l.pick(texts::kernel_su::FAILED), String::new(), Some(0.0)),
            Some(KernelSuEnd::Installed { target, .. } | KernelSuEnd::Restored { target }) => {
                (l.pick(texts::common::DONE), target.clone(), Some(1.0))
            }
        };
        y = widgets::progress_card(&mut c, t, f, y, title, &detail, done);
        if let Some(outcome) = &job.outcome {
            let said = match outcome {
                KernelSuEnd::Installed { target, backup, manager } => {
                    format!("{} {target} · {backup} · {manager}", l.pick(texts::kernel_su::INSTALLED_TO))
                }
                KernelSuEnd::Restored { target } => format!("{} {target}", l.pick(texts::kernel_su::RESTORED)),
                KernelSuEnd::Failed(why) => format!("{} {why}", l.pick(texts::kernel_su::FAILED)),
            };
            y = widgets::footnote(&mut c, t, f, y, &said);
        }
        if let Some(version) = &job.fetched {
            let said = format!("{} {version}", l.pick(texts::kernel_su::DOWNLOADED));
            y = widgets::footnote(&mut c, t, f, y, &said);
        }
        if let Some(why) = &job.fallback {
            let said = format!("{} {why}", l.pick(texts::kernel_su::FALLBACK));
            y = widgets::footnote(&mut c, t, f, y, &said);
        }
        let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::kernel_su::NOTE));
        return Frame::new(t, fit(c, t, y), out, l.pick(texts::kernel_su::TITLE), top);
    }

    let online = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[Row::new(l.pick(texts::kernel_su::ONLINE)).icon(BLUE, Icon::Globe).trail(Trail::Switch(s.kernel_su_online))],
    );
    out.extend(hits(&online.rows, &[Action::Toggle(Switch::KernelSuOnline)]));
    y = online.bottom + t.m.card_gap;
    y = widgets::footnote(&mut c, t, f, y, l.pick(texts::kernel_su::ONLINE_NOTE));

    if status.has_backup {
        let restore_target = status.backup_target.as_deref().or_else(|| picked.map(|k| k.target.as_str())).unwrap_or("boot");
        let restore_label = texts::kernel_su::restore_target(l, restore_target);
        let restore = widgets::list(&mut c, t, f, y, &[Row::new(&restore_label).icon(BLUE, Icon::Restore)]);
        out.extend(hits(&restore.rows, &[Action::RestoreKernelSu]));
        y = restore.bottom + t.m.card_gap;
    }

    let (label, danger) = confirm_label(Confirm::KernelSu, s);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(18.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::KernelSu) });
    y = track.y + track.h;
    y = widgets::footnote(&mut c, t, f, y + t.m.dp(8.0), l.pick(texts::kernel_su::NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::kernel_su::TITLE), top)
}

/// Magisk's boot patcher: the current slot, the target Magisk picks, and the
/// swipe that writes it.
pub fn magisk(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let status = match &s.magisk {
        None => {
            let y = widgets::footnote(&mut c, t, f, top, l.pick(texts::kernel_su::READING));
            return Frame::new(t, fit(c, t, y), out, l.pick(texts::magisk::TITLE), top);
        }
        Some(Err(why)) => {
            let mut row = Row::new(l.pick(texts::kernel_su::NOT_READ));
            row.sub = Some(why.as_str());
            let list = widgets::list(&mut c, t, f, top, &[row]);
            return Frame::new(t, fit(c, t, list.bottom), out, l.pick(texts::magisk::TITLE), top);
        }
        Some(Ok(status)) => status,
    };
    let state = l.pick(if status.installed { texts::kernel_su::INSTALLED } else { texts::kernel_su::NOT_INSTALLED }).to_string();
    let facts = [
        (l.pick(texts::kernel_su::STATUS), state),
        (l.pick(texts::fonts::VERSION), status.version.clone().unwrap_or_else(|| l.pick(texts::kernel_su::NONE).to_string())),
        (l.pick(texts::kernel_su::TARGET), status.target.clone()),
    ];
    let mut y = widgets::info_card(&mut c, t, f, top, &facts);
    y += t.m.dp(10.0);

    if let Some(job) = &s.magisk_job {
        let title = l.pick(texts::magisk::WORKING);
        y = widgets::progress_card(&mut c, t, f, y, title, &status.target, None);
        if let Some(outcome) = &job.outcome {
            let said = match outcome {
                KernelSuEnd::Installed { target, backup, manager } => {
                    format!("{} {target} · {backup} · {manager}", l.pick(texts::kernel_su::INSTALLED_TO))
                }
                KernelSuEnd::Restored { target } => format!("{} {target}", l.pick(texts::kernel_su::RESTORED)),
                KernelSuEnd::Failed(why) => format!("{} {why}", l.pick(texts::kernel_su::FAILED)),
            };
            y = widgets::footnote(&mut c, t, f, y, &said);
        }
        let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::magisk::NOTE));
        return Frame::new(t, fit(c, t, y), out, l.pick(texts::magisk::TITLE), top);
    }

    if status.has_backup {
        let restore_target = status.backup_target.as_deref().unwrap_or(&status.target);
        let restore_label = texts::kernel_su::restore_target(l, restore_target);
        let restore = widgets::list(&mut c, t, f, y, &[Row::new(&restore_label).icon(BLUE, Icon::Restore)]);
        out.extend(hits(&restore.rows, &[Action::RestoreMagisk]));
        y = restore.bottom + t.m.card_gap;
    }

    let (label, danger) = confirm_label(Confirm::Magisk, s);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(18.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Magisk) });
    y = track.y + track.h;
    y = widgets::footnote(&mut c, t, f, y + t.m.dp(8.0), l.pick(texts::magisk::NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::magisk::TITLE), top)
}

/// The modules the phone's own system loads, each with its switch.
pub fn modules(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let mut rows = Vec::new();
    let mut opens = Vec::new();
    match &s.modules {
        None => rows.push(Row::new(l.pick(texts::modules::READING))),
        Some(Err(why)) => {
            let mut row = Row::new(l.pick(texts::modules::NOT_READ));
            row.sub = Some(why.as_str());
            rows.push(row);
        }
        Some(Ok(list)) if list.is_empty() => rows.push(Row::new(l.pick(texts::modules::EMPTY))),
        Some(Ok(list)) => {
            for (at, m) in list.iter().enumerate() {
                let sub = match (m.editable, m.enabled, m.removing, m.pending, m.note.is_empty()) {
                    (false, ..) => l.pick(texts::modules::READ_ONLY),
                    (true, _, true, _, _) => l.pick(texts::modules::REMOVING),
                    (true, true, false, true, _) => l.pick(texts::modules::PENDING),
                    (true, false, false, _, _) => l.pick(texts::local::AVB_OFF),
                    (true, true, false, false, false) => m.note.as_str(),
                    (true, true, false, false, true) => m.about.as_str(),
                };
                let trail = if m.editable { Trail::Switch(m.enabled) } else { Trail::None };
                rows.push(Row::new(&m.name).icon(BLUE, Icon::Layers).subtitle(sub).trail(trail));
                opens.push(Action::ModuleOpen(at));
            }
        }
    }
    let list = widgets::list(&mut c, t, f, top, &rows);
    out.extend(hits(&list.rows, &opens));
    // The switch is part of the row that opens the module, so its own
    // touch target goes over the row: the switch turns it off and on, the
    // rest of the row opens it.
    for (at, row) in list.rows.iter().enumerate() {
        if matches!(s.modules.as_ref(), Some(Ok(list)) if list.get(at).is_some_and(|m| m.editable)) {
            let w = t.m.dp(88.0);
            out.push(Hit { rect: Rect::new(row.x + row.w - w, row.y, w, row.h), action: Action::ModuleToggle(at) });
        }
    }
    let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::modules::NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::modules::TITLE), top)
}

/// One module: what it says of itself, its switch, and its removal mark.
pub fn module_info(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let at = s.module_at.unwrap_or(0);
    let picked = match &s.modules {
        Some(Ok(list)) => list.get(at),
        _ => None,
    };
    let Some(m) = picked else {
        return Frame::new(t, c, Vec::new(), l.pick(texts::modules::TITLE), top);
    };
    let state = match (m.enabled, m.removing) {
        (true, true) => l.pick(texts::modules::REMOVING),
        (true, false) => l.pick(texts::local::AVB_ON),
        (false, _) => l.pick(texts::local::AVB_OFF),
    };
    let facts = [
        (l.pick(texts::fonts::VERSION), m.note.clone()),
        (l.pick(texts::kernel_su::STATUS), state.to_string()),
        (l.pick(texts::common::LOCATION), format!("/data/adb/modules/{}", m.id)),
    ];
    let y = widgets::info_card(&mut c, t, f, top, &facts);
    if !m.editable {
        let y = widgets::footnote(&mut c, t, f, y + t.m.dp(10.0), l.pick(texts::modules::READ_ONLY));
        return Frame::new(t, fit(c, t, y), Vec::new(), l.pick(texts::modules::TITLE), top);
    }
    let switch_label = l.pick(if m.enabled { texts::modules::TURN_OFF } else { texts::modules::TURN_ON });
    let switched =
        widgets::list(&mut c, t, f, y + t.m.dp(10.0), &[Row::new(switch_label).icon(BLUE, Icon::Layers).trail(Trail::Switch(m.enabled))]);
    let remove_label = l.pick(if m.removing { texts::modules::KEEP } else { texts::modules::UNINSTALL });
    let removed = widgets::list(
        &mut c,
        t,
        f,
        switched.bottom + t.m.card_gap,
        &[Row::new(remove_label).icon(RED, Icon::Wipe).tint(t.pal.danger).trail(Trail::None)],
    );
    let mut out = hits(&switched.rows, &[Action::ModuleToggle(at)]);
    out.extend(hits(&removed.rows, &[Action::ModuleRemove(at)]));
    let y = widgets::footnote(&mut c, t, f, removed.bottom, l.pick(texts::modules::UNINSTALL_NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::modules::TITLE), top)
}

/// What flashing and decrypting have said, this phone's own details, and
/// the output as a terminal shows it: plain lines on a card.
pub fn output(cx: &Ctx) -> Frame {
    let (t, f, i, s, l) = (cx.t, cx.f, cx.info, cx.state, cx.state.lang);
    let m = &t.m;
    let mut said = Vec::new();
    let mut phone = format!("{} ({})", i.model, i.codename);
    if let Some(v) = &i.os_version {
        phone.push_str(&format!(" · {v}"));
    }
    if let Some(v) = &i.android {
        phone.push_str(&format!(" · Android {v}"));
    }
    if let Some(slot) = i.slot {
        phone.push_str(&format!(" · {}", slot.letter()));
    }
    said.push(format!("# {phone}"));
    said.push(format!("# {}: {}", l.pick(texts::local::OUTPUT_DATA_PARTITION), fmt::data(l, &s.data)));
    said.push("-".repeat(44));
    if s.output.is_empty() {
        said.push(l.pick(texts::local::OUTPUT_EMPTY).to_string());
    } else {
        said.extend(s.output.iter().cloned());
    }
    let probe = Canvas::new(1, 1);
    let text_w = m.w as f32 - m.margin * 2.0 - m.inner * 2.0;
    let px = m.dp(11.5);
    let mut lines: Vec<(bool, String)> = Vec::new();
    for line in &said {
        let mono = line.is_ascii();
        let face = if mono { &f.mono } else { &f.body };
        for part in widgets::wrap(&probe, face, line, px, text_w) {
            lines.push((mono, part));
        }
    }
    let pitch = m.dp(16.0);
    let top = t.m.content_top;
    let h = top + m.dp(12.0) + pitch * lines.len() as f32 + m.dp(12.0) + m.margin;
    let mut c = Canvas::new(m.w, h.ceil() as u32);
    c.fill_rect(0.0, 0.0, m.w as f32, h, t.pal.bg);
    let card_h = h - top - m.margin;
    let (x, w) = (m.margin, m.w as f32 - m.margin * 2.0);
    c.fill_round_rect(x, top, w, card_h, m.card_radius, t.pal.card);
    c.stroke_round_rect(x, top, w, card_h, m.card_radius, m.dp(0.8), t.pal.track);
    for (k, (mono, line)) in lines.iter().enumerate() {
        let face = if *mono { &f.mono } else { &f.body };
        let ink = if line.starts_with('!') { t.pal.danger } else if line.starts_with('#') || line.starts_with('-') { t.pal.subtitle } else { t.pal.text };
        c.text(face, line, x + m.inner, top + m.dp(12.0) + pitch * (k as f32 + 0.8), px, ink, Some(text_w));
    }
    Frame::new(t, c, Vec::new(), l.pick(texts::local::OUTPUT_TITLE), top)
}

/// Mount manager: the slot's partitions, each with a switch to mount it
/// read-only or unmount it; one that programs are using says which, and
/// stays.
/// The apps the owner installed in the data partition: each by its name, with
/// its package under it and what taking it off does.
pub fn data_apps(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::dataapps::TITLE));
    let bottom = match &s.apps {
        // Nothing is listed until the apps are read, and the reading waits on
        // the data partition: the page says which of the two it is waiting for.
        None => {
            let y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::dataapps::WAITING)).trail(Trail::None)]).bottom;
            match s.data.storage_open() {
                true => y,
                false => widgets::footnote(&mut c, t, f, y, l.pick(texts::decrypt::NEEDED)),
            }
        }
        Some(Err(why)) => {
            let y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::dataapps::UNREADABLE)).trail(Trail::None)]).bottom;
            widgets::footnote(&mut c, t, f, y, why)
        }
        Some(Ok(apps)) if apps.is_empty() => {
            widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::dataapps::NONE)).trail(Trail::None)]).bottom
        }
        Some(Ok(apps)) => {
            let subs: Vec<String> = apps
                .iter()
                .map(|a| match a.size {
                    0 => a.package.clone(),
                    n => format!("{} · {}", a.package, fmt::bytes(n)),
                })
                .collect();
            let rows: Vec<Row> = apps
                .iter()
                .zip(&subs)
                .map(|(a, sub)| Row::new(&a.label).subtitle(sub).trail(Trail::Arrow))
                .collect();
            let list = widgets::list(&mut c, t, f, y, &rows);
            out.extend(list.rows.iter().enumerate().map(|(i, &rect)| Hit { rect, action: Action::DataAppOpen(i) }));
            list.bottom
        }
    };
    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::dataapps::TITLE), top)
}

/// One app: what it holds, and the swipe that takes it off. A short page,
/// so the confirm sits under the app it names instead of at the far end of
/// the long list.
pub fn data_app_info(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let at = s.app_at.unwrap_or(0);
    let picked = s.apps.as_ref().and_then(|rows| rows.as_ref().ok()).and_then(|apps| apps.get(at));
    let Some(a) = picked else {
        return Frame::new(t, c, Vec::new(), l.pick(texts::dataapps::TITLE), top);
    };
    let facts: Vec<(&str, String)> = vec![
        ("包名", a.package.clone()),
        ("名称", a.label.clone()),
        ("位置", a.dir.clone()),
        ("占用", fmt::bytes(a.size)),
    ];
    let mut y = widgets::info_card(&mut c, t, f, top, &facts);
    let row = widgets::list(&mut c, t, f, y + t.m.card_gap, &[
        Row::new(l.pick(texts::dataapps::UNINSTALL)).icon(RED, Icon::Wipe).tint(t.pal.danger).trail(Trail::None),
    ]);
    let mut out = hits(&row.rows, &[Action::DataAppRemove(at)]);
    y = row.bottom;
    if s.asking_app.as_deref() == Some(a.package.as_str()) {
        let asked = texts::dataapps::ask(l, &a.label);
        y = widgets::footnote(&mut c, t, f, y, &asked);
        let (label, danger) = confirm_label(Confirm::DataAppRemove, s);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(20.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::DataAppRemove) });
        y = track.y + track.h;
    }
    Frame::new(t, fit(c, t, y), out, l.pick(texts::dataapps::TITLE), top)
}

pub fn mount(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;

    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::mount::PARTITIONS));
    let bottom = match &s.mounts {
        Err(why) => {
            let y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::mount::UNREADABLE)).trail(Trail::None)]).bottom;
            widgets::footnote(&mut c, t, f, y, why)
        }
        Ok(mounts) if mounts.is_empty() => widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::mount::NONE)).trail(Trail::None)]).bottom,
        Ok(mounts) => {
            let subs: Vec<String> = mounts
                .iter()
                .map(|m| match m.holders.is_empty() {
                    true => m.point.clone(),
                    false => texts::mount::in_use_by(l, &m.point, m.holders.join(l.pick(texts::list::SEPARATOR))),
                })
                .collect();
            let rows: Vec<Row> = mounts
                .iter()
                .zip(&subs)
                .map(|(m, sub)| {
                    let trail = if m.holders.is_empty() { Trail::Switch(m.mounted) } else { Trail::Text(l.pick(texts::mount::IN_USE)) };
                    Row::new(&m.base).subtitle(sub).trail(trail)
                })
                .collect();
            let list = widgets::list(&mut c, t, f, y, &rows);
            out.extend(list.rows.iter().zip(mounts).enumerate().map(|(i, (&rect, m))| {
                let action = match m.holders.is_empty() {
                    true => Action::MountToggle(i),
                    false => Action::Unavailable(l.pick(texts::mount::CANT_UNMOUNT_IN_USE)),
                };
                Hit { rect, action }
            }));
            let y = match &s.mount_failure {
                Some(failure) => widgets::footnote(&mut c, t, f, list.bottom, &fmt::mount_failure(l, failure)),
                None => list.bottom,
            };
            let about = match cx.info.slot.map(|s| s.letter()) {
                Some(slot) => texts::mount::shows_slot(l, slot),
                None => l.pick(texts::mount::SHOWS).into(),
            };
            widgets::footnote(&mut c, t, f, y, &about)
        }
    };

    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::page::MOUNT), top)
}

/// About this device, modelled on the stock「我的设备」: the wordmark, the
/// version and its author over a moving colour field, and the summary,
/// hardware and link cards scrolling over it. Only the cards are drawn
/// here; the canvas is clear wherever the field shows.
pub fn about(cx: &Ctx) -> Frame {
    if cx.state.upstream_ui() {
        about_upstream(cx)
    } else {
        about_madrid(cx)
    }
}

/// The upstream About page: the Skyward wordmark over the theme's moving
/// light field, with the facts and spec cards scrolling over it.
fn about_upstream(cx: &Ctx) -> Frame {
    let (t, f) = (cx.t, cx.f);
    let m = &t.m;
    let (_, _, bottom) = about_cards_upstream(cx, &mut Canvas::band(m.w, m.h * 3, 0..0, 0..0, Rgba { r: 0, g: 0, b: 0, a: 0 }));
    let mut c = Canvas::new(m.w, fitted(t, bottom));
    let (out, summary_top, bottom) = about_cards_upstream(cx, &mut c);
    let canvas = fit(c, t, bottom);
    let art = HeroArt {
        wordmark: widgets::wordmark(t, f, "Skyward", m.dp(233.7), m.dp(37.8)),
        version: widgets::version_line(t, f, VERSION),
        author: widgets::author_line(t, f, AUTHOR),
        runs: canvas.runs(),
    };
    Frame { header: false, hero: Some(art), ..Frame::new(t, canvas, out, cx.state.lang.pick(texts::page::ABOUT), summary_top) }
}

/// The About page's cards on `c`, as in upstream: what touching them does,
/// where the first starts, and where the last ends.
fn about_cards_upstream(cx: &Ctx, c: &mut Canvas) -> (Vec<Hit>, f32, f32) {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let m = &t.m;
    let tone = Tone::hero(t);
    let mut out = Vec::new();
    let storage = i.storage.as_ref().map(|s| fmt::storage_used(s).unwrap_or_else(|| fmt::capacity(s.total)));
    let mut facts = vec![Fact { title: l.pick(texts::specs::MODEL), value: i.model.clone(), link: storage.is_none() }];
    if let Some(storage) = storage {
        facts.push(Fact { title: l.pick(texts::specs::STORAGE), value: storage, link: true });
    }
    let link = facts.len() - 1;
    if let Some(v) = &i.os_version {
        facts.push(Fact { title: l.pick(texts::specs::OS_VERSION), value: v.clone(), link: false });
    }
    if let Some(r) = &i.android {
        facts.push(Fact { title: l.pick(texts::specs::ANDROID_VERSION), value: r.clone(), link: false });
    }
    let summary = widgets::facts(c, t, f, m.dp(490.7), &facts, &tone);
    out.push(Hit { rect: summary.rows[link], action: Action::Open(Screen::Specs) });
    let mut specs = Vec::new();
    if let Some(processor) = soc(l, i).map(str::to_string).or_else(|| i.cpu.as_ref().map(|cpu| fmt::cpu(l, cpu))) {
        specs.push((l.pick(texts::specs::PROCESSOR), processor));
    }
    if let Some(ram) = i.ram_kib {
        specs.push((l.pick(texts::specs::RAM), fmt::ram(ram)));
    }
    if let Some(design) = i.battery.as_ref().and_then(|b| b.design) {
        specs.push((l.pick(texts::specs::BATTERY_CAPACITY), fmt::mah(design)));
    }
    if let Some(d) = i.screen {
        specs.push((l.pick(texts::specs::SCREEN_SIZE), fmt::inches(d)));
    }
    if let Some(p) = i.panel {
        specs.push((l.pick(texts::specs::RESOLUTION), fmt::panel(p)));
    }
    let y = widgets::spec_card(c, t, f, summary.bottom + m.card_gap, &fmt::model_lines(&i.model), &specs, &tone);
    let links = widgets::list_toned(c, t, f, y + m.card_gap, &[Row::new(l.pick(texts::page::SPECS)), Row::new(l.pick(texts::page::LOGS))], &tone);
    out.extend(hits(&links.rows, &[Action::Open(Screen::Specs), Action::Open(Screen::Logs)]));
    (out, summary.rows[0].y, links.bottom)
}

/// The madrid About page, used by the four themes after the upstream one.
fn about_madrid(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let m = &t.m;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let (x, inner) = (m.margin, m.inner);
    let w = m.w as f32 - m.margin * 2.0;

    // The identity card: the name, the codename and what state the phone is
    // in right now, with the phone's outline at the right.
    let hh = m.dp(118.0);
    c.fill_round_rect(x, top, w, hh, m.card_radius, t.pal.card);
    let room = w - inner * 2.0 - m.dp(64.0);
    c.text_top(&f.title, &i.model, x + inner, top + m.dp(20.0), m.dp(22.0), t.pal.text, Some(room));
    c.text_top(&f.body, &i.codename, x + inner, top + m.dp(48.0), m.sub_px, t.pal.subtitle, Some(room));
    let slot = i.slot.map(|s| s.letter()).unwrap_or("");
    let lock = match i.boot.unlocked {
        Some(true) => l.pick(texts::specs::UNLOCKED),
        Some(false) => l.pick(texts::specs::LOCKED),
        None => "",
    };
    let data = fmt::data(l, &cx.state.data).to_string();
    let mut state = format!("{} {}", l.pick(texts::slot::CURRENT), slot);
    for part in [data.as_str(), lock] {
        if !part.is_empty() {
            state.push_str(" \u{b7} ");
            state.push_str(part);
        }
    }
    c.text_top(&f.body, &state, x + inner, top + m.dp(76.0), m.sub_px, t.pal.accent, Some(room));
    icons::glyph(&mut c, Icon::Phone, x + w - inner - m.dp(26.0), top + m.dp(48.0), m.dp(50.0), t.pal.chevron);
    let mut y = top + hh + m.card_gap;

    // The system the phone runs.
    y = widgets::section(&mut c, t, f, y, l.pick(texts::about::SYSTEM));
    let version = i.os_version.clone().unwrap_or_default();
    let android = i.android.clone().unwrap_or_default();
    let rows = [
        Row::new(l.pick(texts::specs::OS_VERSION)).trail(Trail::Value(&version)),
        Row::new(l.pick(texts::specs::ANDROID_VERSION)).trail(Trail::Value(&android)),
        Row::new(l.pick(texts::specs::KERNEL_VERSION)).trail(Trail::Value(i.kernel.as_deref().unwrap_or_default())),
    ];
    let system = widgets::list(&mut c, t, f, y, &rows);
    y = system.bottom + m.card_gap;

    // Skyward itself, and where its licences are.
    y = widgets::section(&mut c, t, f, y, "Skyward");
    let built = env!("SKYWARD_BUILD_TIME");
    let by = env!("SKYWARD_BUILD_BY");
    let rows = [
        Row::new(l.pick(texts::specs::RECOVERY_VERSION)).trail(Trail::Value(VERSION)),
        Row::new(l.pick(texts::local::BUILT_BY)).trail(Trail::Value(by)),
        Row::new(l.pick(texts::local::BUILT_AT)).trail(Trail::Value(built)),
        Row::new(l.pick(texts::page::LICENSE)),
    ];
    let sky = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&sky.rows[3..], &[Action::Open(Screen::License)]));
    y = sky.bottom + m.card_gap;

    // What it runs on.
    y = widgets::section(&mut c, t, f, y, l.pick(texts::about::BATTERY_STORAGE));
    let storage = i.storage.as_ref().map(|s| fmt::storage_used(s).unwrap_or_else(|| fmt::capacity(s.total))).unwrap_or_default();
    let level = i.battery.as_ref().map(|b| fmt::level(l, b)).unwrap_or_default();
    let wear = i.battery.as_ref().and_then(|b| fmt::wear(l, b));
    let cycles = i.battery.as_ref().and_then(|b| b.cycles).map(|n| n.to_string());
    let temp = i.battery.as_ref().and_then(|b| b.temp).map(fmt::celsius);
    let cpu = i.temperatures.cpu.map(fmt::celsius);
    let wifi = i.temperatures.wifi.map(fmt::celsius);
    let mut rows = vec![Row::new(l.pick(texts::about::BATTERY)).trail(Trail::Value(&level))];
    if let Some(wear) = &wear {
        rows.push(Row::new(l.pick(texts::specs::HEALTH)).trail(Trail::Value(wear.as_str())));
    }
    if let Some(cycles) = &cycles {
        rows.push(Row::new(l.pick(texts::specs::CHARGE_CYCLES)).trail(Trail::Value(cycles.as_str())));
    }
    if let Some(temp) = &temp {
        rows.push(Row::new(l.pick(texts::specs::TEMPERATURE)).trail(Trail::Value(temp.as_str())));
    }
    if let Some(cpu) = &cpu {
        rows.push(Row::new(l.pick(texts::specs::CPU_TEMPERATURE)).trail(Trail::Value(cpu.as_str())));
    }
    if let Some(wifi) = &wifi {
        rows.push(Row::new(l.pick(texts::specs::WIFI_TEMPERATURE)).trail(Trail::Value(wifi.as_str())));
    }
    rows.push(Row::new(l.pick(texts::specs::STORAGE)).trail(Trail::Value(&storage)));
    let power = widgets::list(&mut c, t, f, y, &rows);
    y = power.bottom + m.card_gap;

    // The whole spec sheet, one tap down.
    let more = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::page::SPECS)),
        Row::new(l.pick(texts::page::LOGS)),
    ]);
    out.extend(hits(&more.rows, &[Action::Open(Screen::Specs), Action::Open(Screen::Logs)]));
    y = more.bottom;

    Frame::new(t, c.crop_height(fitted(t, y)), out, l.pick(texts::page::ABOUT), top)
}

/// The phone's processor by its marketing name in `l`, from the phone's
/// settings, or else by its cores.
fn soc(l: Lang, i: &DeviceInfo) -> Option<&str> {
    i.soc.as_ref().map(|n| l.among(n.hans.as_str(), n.hant.as_str(), n.en.as_str()))
}

/// Every reading the recovery has, modelled on the stock「全部参数与信息」.
pub fn specs(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let gap = t.m.card_gap;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;

    let mut rows: Vec<(&str, String)> = vec![
        (l.pick(texts::specs::MODEL), i.model.clone()),
        (l.pick(texts::specs::CODENAME), i.codename.clone()),
    ];
    let cpu = match (soc(l, i), i.cpu.as_ref().map(|cpu| fmt::cpu(l, cpu))) {
        (Some(soc), Some(cpu)) => Some(format!("{soc}\n{cpu}")),
        (Some(soc), None) => Some(soc.to_string()),
        (None, cpu) => cpu,
    };
    if let Some(cpu) = cpu {
        rows.push((l.pick(texts::specs::PROCESSOR), cpu));
    }
    if let Some(ram) = i.ram_kib {
        rows.push((l.pick(texts::specs::RAM), fmt::ram(ram)));
    }
    if let Some(p) = i.panel {
        rows.push((l.pick(texts::specs::RESOLUTION), fmt::panel(p)));
    }
    if let Some(screen) = i.screen {
        rows.push((l.pick(texts::specs::SCREEN_SIZE), fmt::inches(screen)));
    }
    if let Some(storage) = &i.storage {
        rows.push((l.pick(texts::specs::STORAGE), fmt::capacity(storage.total)));
    }
    if let Some(b) = &i.battery {
        if let Some(design) = b.design {
            rows.push((l.pick(texts::specs::BATTERY_CAPACITY), fmt::mah(design)));
        }
        if let Some(temp) = b.temp {
            rows.push((l.pick(texts::specs::TEMPERATURE), fmt::celsius(temp)));
        }
        if let Some(wear) = fmt::wear(l, b) {
            rows.push((l.pick(texts::specs::HEALTH), wear));
        }
        if let Some(cycles) = b.cycles {
            rows.push((l.pick(texts::specs::CHARGE_CYCLES), texts::specs::cycles(l, cycles)));
        }
        if let Some(voltage) = b.voltage {
            rows.push((l.pick(texts::specs::VOLTAGE), fmt::volts(voltage)));
        }
    }
    if let Some(t) = i.temperatures.cpu {
        rows.push((l.pick(texts::specs::CPU_TEMPERATURE), fmt::celsius(t)));
    }
    if let Some(t) = i.temperatures.wifi {
        rows.push((l.pick(texts::specs::WIFI_TEMPERATURE), fmt::celsius(t)));
    }
    if let Some(v) = &i.os_version {
        rows.push((l.pick(texts::specs::OS_VERSION), v.clone()));
    }
    if let Some(r) = &i.android {
        rows.push((l.pick(texts::specs::ANDROID_VERSION), fmt::android(l, r, i.security_patch.as_ref())));
    }
    if let Some(kernel) = &i.kernel {
        rows.push((l.pick(texts::specs::KERNEL_VERSION), kernel.clone()));
    }
    if let Some(s) = i.slot {
        rows.push((l.pick(texts::slot::CURRENT), s.letter().to_string()));
        rows.push((l.pick(texts::page::UPDATE), fmt::snapshot(l, &i.snapshot).to_string()));
    }
    if let Some(unlocked) = i.boot.unlocked {
        let state = if unlocked { texts::specs::UNLOCKED } else { texts::specs::LOCKED };
        rows.push(("Bootloader", l.pick(state).to_string()));
    }
    if let Some(v) = &i.boot.verified {
        rows.push((l.pick(texts::specs::VERIFIED_BOOT), fmt::verified(l, v)));
    }
    rows.push((l.pick(texts::specs::DATA_PARTITION), fmt::data(l, &cx.state.data).to_string()));
    let root = match (&i.root.solution, &i.root.partition) {
        (Some(solution), Some(partition)) => format!("{solution} / {partition}"),
        (Some(solution), None) => solution.clone(),
        _ => l.pick(texts::specs::NOT_INSTALLED).to_string(),
    };
    rows.push((l.pick(texts::specs::ROOT), root));
    rows.push(("Skyward", VERSION.to_string()));

    let y = widgets::info_card(&mut c, t, f, top, &rows);
    let links = widgets::list(&mut c, t, f, y + gap, &[
        Row::new(l.pick(texts::page::LICENSE)).trail(Trail::Value("AGPL-3.0")),
        Row::new(l.pick(texts::page::FONTS)).trail(Trail::Value("MiSans")),
    ]);
    out.extend(hits(&links.rows, &[Action::Open(Screen::License), Action::Open(Screen::FontLicense)]));
    Frame::new(t, fit(c, t, links.bottom), out, l.pick(texts::page::SPECS), top)
}

/// The data partition and its users' own files. The page opens the
/// partition as it shows, which is how it learns each user's screen lock;
/// a user whose files wait on one is asked with the control that lock is
/// answered with, from the start.
pub fn decrypt(cx: &Ctx) -> Frame {
    let (c, l) = (page(cx), cx.state.lang);
    match &cx.state.data {
        Data::Locked { user, keys, checking } => code(cx, c, *user, *keys, *checking),
        Data::Closed | Data::Opening => data_status(
            cx,
            c,
            Icon::Lock,
            l.pick(texts::decrypt::DATA_PARTITION),
            // A lock kept is being handed on by itself: the page says so
            // rather than that the screen lock is being read, which is what
            // it says before anything is known.
            Some(if cx.state.remember_lock {
                l.pick(texts::decrypt::KEPT_LOCK_IN_USE)
            } else {
                l.pick(texts::decrypt::READING_LOCK)
            }),
            None,
        ),
        Data::Open => {
            // The switch is here too, and a lock is dropped from here: once one
            // is kept the decrypt page opens straight into the menu, so this is
            // where it is come back to in order to stop keeping it.
            let mut frame = data_status(
                cx,
                c,
                Icon::Folder,
                l.pick(texts::decrypt::DECRYPTED),
                Some(l.pick(texts::decrypt::SEE_FILES)),
                None,
            );
            let (t, m) = (cx.t, &cx.t.m);
            let y = m.dp(150.0) + m.dp(98.0) + m.dp(52.0) + m.dp(24.0);
            let said = match cx.state.remember_lock {
                true => l.pick(texts::decrypt::LOCK_KEPT),
                false => l.pick(texts::decrypt::LOCK_NOT_KEPT),
            };
            let row = widgets::list(
                &mut frame.canvas,
                t,
                cx.f,
                y,
                &[Row::new(said).icon(if cx.state.remember_lock { BLUE } else { SLATE }, Icon::Lock).trail(Trail::Switch(cx.state.remember_lock))],
            );
            frame.hits.extend(hits(&row.rows, &[Action::Toggle(Switch::RememberLock)]));
            frame
        }
        Data::Failed(why) => data_status(cx, c, Icon::Lock, l.pick(texts::decrypt::FAILED), None, Some(why)),
        Data::Erased => data_status(cx, c, Icon::Wipe, l.pick(texts::data::ERASED), Some(l.pick(texts::decrypt::MADE_ANEW)), None),
    }
}

/// How far apart, in dp, the lines of the Decrypt page's title are where
/// it takes more than one.
const TITLE_PITCH: f32 = 32.0;

/// Where the partition stands, under its sign: a line on it, or why it
/// did not open and a way to try again; then the way off the page.
fn data_status(cx: &Ctx, mut c: Canvas, icon: Icon, title: &str, note: Option<&str>, why: Option<&str>) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let m = &t.m;
    let x = m.w as f32 / 2.0;
    let sign_cy = m.dp(150.0);
    c.fill_circle(x, sign_cy, m.dp(30.0), t.pal.card);
    icons::glyph(&mut c, icon, x, sign_cy, m.dp(40.0), t.pal.accent);
    // What stands under the title moves down by the lines the title takes.
    let room = m.w as f32 - m.title_x * 2.0;
    let more = widgets::centred(&mut c, &f.heading, title, x, sign_cy + m.dp(64.0), m.dp(24.0), m.dp(TITLE_PITCH), t.pal.text, room);
    if let Some(note) = note {
        widgets::centred(&mut c, &f.body, note, x, sign_cy + m.dp(98.0) + more, m.sub_px, m.sub_pitch, t.pal.subtitle, room);
    }
    let mut out = Vec::new();
    if let Some(why) = why {
        widgets::paragraph(&mut c, t, f, sign_cy + m.dp(88.0) + more, why);
        let again = widgets::button(&mut c, t, f, m.h as f32 * 0.62, l.pick(texts::common::TRY_AGAIN));
        out.push(Hit { rect: again, action: Action::OpenData });
    }
    let leave_cy = m.h as f32 - m.dp(64.0);
    let leave = l.pick(if matches!(cx.state.data, Data::Open | Data::Erased) { texts::common::DONE } else { texts::decrypt::NOT_NOW });
    c.text_center(&f.heading, leave, x, leave_cy, m.row_title_px, t.pal.accent);
    out.push(Hit { rect: Rect::new(x - m.dp(80.0), leave_cy - m.dp(24.0), m.dp(160.0), m.dp(48.0)), action: Action::Skip });
    Frame { header: false, ..Frame::new(t, c, out, l.pick(texts::page::DECRYPT), 0.0) }
}

/// A user's own files wait on their screen lock: the control it is
/// answered with, which takes nothing while what was entered is checked,
/// nor while the phone's secure hardware holds off further tries for a
/// time the page counts down, the control drawn at rest meanwhile. Under
/// the title the page says how the hardware turned the last try down, in
/// the colour of what went wrong.
fn code(cx: &Ctx, mut c: Canvas, user: u32, keys: Keys, checking: bool) -> Frame {
    use crate::app::TurnedDown;
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let x = m.w as f32 / 2.0;
    let mut out = Vec::new();
    let title = match (keys == Keys::Pattern, user) {
        (true, 0) => l.pick(texts::decrypt::DRAW_PATTERN).to_string(),
        (true, user) => texts::decrypt::draw_pattern_of(l, user),
        (false, 0) => l.pick(texts::decrypt::ENTER_LOCK).to_string(),
        (false, user) => texts::decrypt::enter_lock_of(l, user),
    };
    let held_off = matches!(s.turned_down, Some(TurnedDown::Wait { .. }));
    let takes = !checking && !held_off;
    let (note, ink) = match s.turned_down {
        _ if checking => (l.pick(texts::decrypt::CHECKING).to_string(), t.pal.subtitle),
        None => (l.pick(texts::decrypt::TO_SEE_FILES).to_string(), t.pal.subtitle),
        Some(TurnedDown::Wrong) if keys == Keys::Pattern => (l.pick(texts::decrypt::WRONG_PATTERN).to_string(), t.pal.danger),
        Some(TurnedDown::Wrong) => (l.pick(texts::decrypt::WRONG_PASSWORD).to_string(), t.pal.danger),
        Some(TurnedDown::Later) => (l.pick(texts::decrypt::TRY_LATER).to_string(), t.pal.danger),
        Some(TurnedDown::Wait { left, .. }) => (texts::decrypt::retry_in(l, left), t.pal.danger),
    };
    // The words and the card stand as one block, centred in the room the
    // keys leave above them.
    let keys_top = match keys {
        Keys::Letters => m.h as f32 - widgets::keyboard_height(t),
        Keys::Digits => typing_top(t, widgets::keypad_height(t)),
        Keys::Pattern => m.h as f32,
    };
    let room = m.w as f32 - m.title_x * 2.0;
    let top = match keys {
        Keys::Pattern => m.dp(130.0) - m.dp(12.0),
        _ => ((keys_top - m.dp(CODE_BLOCK_DP)) / 2.0).max(m.dp(CODE_BLOCK_TOP_DP)),
    };
    let title_cy = top + m.dp(12.0);
    let more = widgets::centred(&mut c, &f.heading, &title, x, title_cy, m.dp(24.0), m.dp(TITLE_PITCH), t.pal.text, room);
    let note_cy = title_cy + m.dp(36.0) + more;
    let more = more + widgets::centred(&mut c, &f.body, &note, x, note_cy, m.sub_px, m.sub_pitch, ink, room);
    let field_top = match keys {
        Keys::Pattern => m.h as f32 - m.dp(26.0),
        _ => note_cy + m.dp(64.0) + more,
    };
    let mut pattern = None;
    let mut field = None;
    match keys {
        Keys::Letters => {
            let top = m.h as f32 - widgets::keyboard_height(t);
            let caps = widgets::keyboard(&mut c, t, f, l, top, s.layer, &s.keys_held(), l.pick(texts::page::DECRYPT));
            if takes {
                out.extend(caps.into_iter().map(|(rect, cap)| Hit { rect, action: Action::Type(cap) }));
            }
            if held_off {
                widgets::resting(&mut c, t, Rect::new(0.0, top, m.w as f32, widgets::keyboard_height(t)));
            }
        }
        Keys::Pattern => {
            // The grid keeps clear of the screen's sides, where a thumb
            // reaching the outer dots would have nothing to spare.
            let span = (m.w as f32 - m.dp(128.0)).max(m.dp(180.0)).min(m.dp(300.0));
            let cy = m.dp(300.0) + span / 2.0;
            widgets::pattern_lock(&mut c, t, x, cy, span, &s.pattern, s.turned_down.is_some());
            if takes {
                out.push(Hit { rect: Rect::new(x - span, cy - span, span * 2.0, span * 2.0), action: Action::Pattern });
                pattern = Some((x, cy, span));
            }
            // A pattern turned down shows through until it is wiped; the
            // grid rests once it is empty.
            if held_off && s.pattern.is_empty() {
                let reach = widgets::pattern_reach(t, span);
                widgets::resting(&mut c, t, Rect::new(x - reach, cy - reach, reach * 2.0, reach * 2.0));
            }
        }
        Keys::Digits => {
            let top = typing_top(t, widgets::keypad_height(t));
            let caps = widgets::keypad(&mut c, t, f, l, top, &s.keys_held());
            if takes {
                out.extend(caps.into_iter().map(|(rect, cap)| Hit { rect, action: Action::Type(cap) }));
            }
            if held_off {
                widgets::resting(&mut c, t, Rect::new(0.0, top, m.w as f32, widgets::keypad_height(t)));
            }
        }
    }
    // Where the typing control starts, for the switch and note that sit above it.
    let bottom = match keys {
        Keys::Pattern => m.h as f32 - m.dp(26.0),
        _ => keys_top,
    };
    // Above the control that types: the switch that has what is typed here
    // kept, so this page opens the data partition by itself at the next
    // starts; and, while it is being turned on, what that puts at risk and
    // the slide that agrees to it. All of it sits clear of the keyboard, and
    // is laid out upwards from it so that a long note does not run into it.
    let switch_row = Row::new(l.pick(texts::decrypt::REMEMBER_LOCK)).trail(Trail::Switch(s.remember_lock));
    // The dots sit at `bottom - 92 dp`, and the switch goes above them; the
    // note and the slide go above the switch, laid out upwards so that a long
    // note runs towards the title rather than into the keys.
    let below = bottom - m.dp(92.0) - t.m.dp(20.0);
    let kept = widgets::list(&mut c, t, f, below - t.m.row_h, &[switch_row]);
    out.extend(hits(&kept.rows, &[Action::Toggle(Switch::RememberLock)]));
    let above = below - t.m.row_h;
    if s.asking_remember || s.remember_lock {
        // Laid out on a scratch canvas to learn how tall the note is, then
        // drawn where it fits above the switch.
        let said = l.pick(texts::decrypt::REMEMBER_LOCK_NOTE);
        let mut probe = Canvas::new(m.w, m.h);
        let end = widgets::footnote(&mut probe, t, f, 0.0, said);
        let tall = end - 0.0;
        let slide = if s.asking_remember { t.m.dp(56.0) + t.m.dp(12.0) } else { 0.0 };
        let top = above - t.m.dp(10.0) - tall - slide;
        let drawn = widgets::footnote(&mut c, t, f, top, said);
        if s.asking_remember {
            let (label, danger) = confirm_label(Confirm::KeepLock, s);
            let track = widgets::confirm(&mut c, t, f, drawn + t.m.dp(12.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(Confirm::KeepLock) });
        }
    }
    // The code stands in a card of its own above the keys.
    if keys != Keys::Pattern {
        let r = code_field(&mut c, t, f, field_top, s.code.chars().count(), l.pick(texts::local::ENTER_CODE));
        field = Some(r);
    }
    // The way off the page keeps to the screen's foot, but for the
    // keyboard shown, which leaves no room below and whose field the words
    // then stand under.
    let skip_cy = match field {
        Some(r) if keys == Keys::Letters => r.y + r.h + m.dp(40.0),
        _ => m.h as f32 - m.dp(NOT_NOW_FOOT_DP),
    };
    c.text_center(&f.heading, l.pick(texts::decrypt::NOT_NOW), x, skip_cy, m.row_title_px, t.pal.accent);
    out.push(Hit { rect: Rect::new(x - m.dp(80.0), skip_cy - m.dp(24.0), m.dp(160.0), m.dp(48.0)), action: Action::Skip });
    Frame { header: false, pattern, ..Frame::new(t, c, out, l.pick(texts::page::DECRYPT), 0.0) }
}

/// The band at the screen's foot kept for the way off the page, how far
/// above it the keypad stands, and where the card the code is typed into
/// rests.
const NOT_NOW_FOOT_DP: f32 = 48.0;
const TYPING_FOOT_DP: f32 = 80.0;
const CODE_FIELD_DP: f32 = 52.0;
const CODE_FIELD_SIDE_DP: f32 = 50.0;
const CODE_BLOCK_DP: f32 = 164.0;
const CODE_BLOCK_TOP_DP: f32 = 88.0;

/// Where the keypad stands, `height` tall: its foot held above the
/// screen's edge, never crowding the page's title.
fn typing_top(t: &Theme, height: f32) -> f32 {
    (t.m.h as f32 - t.m.dp(TYPING_FOOT_DP) - height).max(t.m.dp(190.0))
}

/// The card the code is typed into: its dots centred, or what to type
/// while it holds none.
fn code_field(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, typed: usize, placeholder: &str) -> Rect {
    let m = &t.m;
    let side = m.dp(CODE_FIELD_SIDE_DP);
    let r = Rect::new(side, top, m.w as f32 - side * 2.0, m.dp(CODE_FIELD_DP));
    c.fill_round_rect(r.x, r.y, r.w, r.h, m.dp(16.0), t.pal.card);
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    match typed {
        0 => c.text_center(&f.body, placeholder, cx, cy, m.sub_px, t.pal.placeholder),
        n => widgets::code_dots(c, t, cx, cy, n),
    }
    r
}

/// Reboot target picker with a swipe-to-confirm control. With emergency
/// download chosen, what the phone does there and how it is brought out
/// stand above the control, which is that target's own.
pub fn reboot(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let mut y = widgets::section_first(&mut c, t, f, top, l.pick(texts::reboot::TO));
    let rows: Vec<Row> = REBOOT_TARGETS
        .iter()
        .enumerate()
        .map(|(k, &(title, sub))| {
            let r = Row::new(l.pick(title)).trail(Trail::Check(s.reboot == k));
            match sub {
                Some(text) => r.subtitle(l.pick(text)),
                None => r,
            }
        })
        .collect();
    let targets = widgets::list(&mut c, t, f, y, &rows);
    let picks: Vec<Action> = (0..TARGETS.len()).map(Action::RebootTarget).collect();
    out.extend(hits(&targets.rows, &picks));
    y = targets.bottom;
    if let Some(slot) = cx.info.slot {
        let next = match &s.boot_slots {
            Some(Ok(slots)) if slots.active == slot => texts::reboot::current(l, slot.letter()),
            Some(Ok(slots)) => slots.active.letter().to_string(),
            Some(Err(_)) => l.pick(texts::common::UNREADABLE).to_string(),
            None => String::new(),
        };
        y = widgets::section(&mut c, t, f, y, l.pick(texts::slot::TITLE));
        let slots = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::reboot::NEXT_BOOT)).trail(Trail::Value(&next))]);
        out.extend(hits(&slots.rows, &[Action::Open(Screen::Slot)]));
        y = slots.bottom;
    }
    let which = crate::app::reboot_confirm(TARGETS[s.reboot]);
    if which == Confirm::Edl {
        use texts::reboot::edl;
        let points = [l.pick(edl::SCREEN), l.pick(edl::COMPUTER), l.pick(edl::LEAVE)];
        y = widgets::notes(&mut c, t, f, y + t.m.card_gap, l.pick(edl::ONCE_THERE), &points);
    }
    let (label, danger) = confirm_label(which, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(which) });
    Frame::new(t, fit(c, t, track.y + track.h), out, l.pick(texts::page::REBOOT), top)
}

/// Installing, opened from the home page: the system on the phone now, and
/// where a package can come from.
pub fn install(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let m = &t.m;
    let mut c = long_page(cx);
    let top = m.content_top;
    let x = m.margin;
    let w = m.w as f32 - x * 2.0;
    let mut out = Vec::new();
    let accent = t.pal.accent;
    let bright = 0.2126 * accent.r as f32 + 0.7152 * accent.g as f32 + 0.0722 * accent.b as f32;
    let on_accent = if bright > 150.0 { Rgba::rgb(7, 14, 11) } else { Rgba::rgb(255, 255, 255) };
    let hair = m.dp(0.67);
    let edge = mix(t.pal.card, t.pal.text, if t.dark { 0.10 } else { 0.08 });
    let hairline = mix(t.pal.card, t.pal.text, if t.dark { 0.12 } else { 0.10 });
    let r_card = m.dp(16.0);

    let data = &cx.state.data;
    let (storage, from_storage) = if data.storage_open() {
        (texts::install::CHOOSE_IN_STORAGE, Action::Open(Screen::Choose(Place::Storage)))
    } else if *data == Data::Erased {
        (texts::data::ERASED, Action::Open(Screen::Decrypt))
    } else {
        (texts::decrypt::NEEDED, Action::Open(Screen::Decrypt))
    };
    let usb = match &cx.state.usb_drive {
        Some(UsbDrive::Shown) => texts::install::CHOOSE_ON_USB_DRIVE,
        Some(UsbDrive::Unreadable(_)) => texts::usb_drive::UNREADABLE,
        None => texts::usb_drive::WANTED,
    };
    let sideload = l.pick(texts::install::SIDELOAD);

    // ===== system + target-slot summary =====
    let sy = top;
    let sh = m.dp(110.0);
    c.fill_round_rect(x, sy, w, sh, r_card, t.pal.card);
    c.stroke_round_rect(x, sy, w, sh, r_card, hair, edge);
    let lx = x + m.dp(13.33);
    c.text_vc(&f.body, l.pick(texts::install::CURRENT_SYSTEM), lx, sy + m.dp(13.0), m.dp(8.67), t.pal.subtitle, None);
    let os_text = i.os_version.clone().unwrap_or_else(|| "—".to_string());
    c.text_vc(&f.strong, &os_text, lx, sy + m.dp(30.67), m.dp(14.67), t.pal.text, Some(w - m.dp(94.0)));
    let mut subline = String::new();
    if let Some(android) = &i.android {
        subline.push_str(&format!("Android {android}"));
    }
    if let Some(p) = &i.security_patch {
        if !subline.is_empty() {
            subline.push_str(" · ");
        }
        subline.push_str(&format!("{} {:04}-{:02}-{:02}", l.pick(texts::install::SECURITY_PATCH), p.year, p.month, p.day));
    }
    c.text_vc(&f.body, &subline, lx, sy + m.dp(46.67), m.dp(8.33), t.pal.subtitle, Some(w - m.dp(94.0)));
    c.fill_rect(lx, sy + m.dp(58.0), w - m.dp(26.67), hair, hairline);
    if let Some(slot) = i.slot {
        let detail = texts::install::slot_detail(l, slot.letter(), slot.other().letter());
        c.text_vc(&f.body, &detail, lx, sy + m.dp(74.0), m.dp(8.67), accent, Some(w - m.dp(40.0)));
        let bs = m.dp(29.33);
        let box_gap = m.dp(13.33);
        let right = x + w - m.dp(13.33);
        let bx = right - bs * 2.0 - box_gap;
        let by = sy + m.dp(14.0);
        let label_y = sy + m.dp(7.33);
        c.text_center_in(&f.body, l.pick(texts::slot::CURRENT), bx + bs / 2.0, label_y, m.dp(7.33), t.pal.subtitle, bs + m.dp(14.0));
        c.text_center_in(&f.body, l.pick(texts::install::TARGET_SLOT), bx + bs + box_gap + bs / 2.0, label_y, m.dp(7.33), t.pal.subtitle, bs + m.dp(14.0));
        c.fill_round_rect(bx, by, bs, bs, m.dp(10.0), accent);
        c.text_center(&f.strong, &slot.letter().to_string(), bx + bs / 2.0, by + bs / 2.0, m.dp(14.67), on_accent);
        let ax = bx + bs + box_gap;
        c.fill_round_rect(ax, by, bs, bs, m.dp(10.0), mix(t.pal.card, accent, 0.12));
        c.stroke_round_rect(ax, by, bs, bs, m.dp(10.0), m.dp(1.0), accent);
        c.text_center(&f.strong, &slot.other().letter().to_string(), ax + bs / 2.0, by + bs / 2.0, m.dp(14.67), accent);
        let mid_y = by + bs / 2.0;
        let a0 = bx + bs + m.dp(2.67);
        let a1 = ax - m.dp(2.0);
        c.line(a0, mid_y, a1, mid_y, m.dp(1.33), t.pal.subtitle);
        c.fill_convex(&[(a1 - m.dp(3.33), mid_y - m.dp(2.67)), (a1, mid_y), (a1 - m.dp(3.33), mid_y + m.dp(2.67))], t.pal.subtitle);
    }
    let mut y = sy + sh;

    // ===== ways to install =====
    let ways_y = y + m.dp(12.0);
    c.text_vc(&f.heading, l.pick(texts::install::WAYS), x, ways_y, m.dp(9.33), mix(t.pal.text, t.pal.subtitle, 0.2), None);
    y = ways_y + m.dp(12.67);

    let primary_h = m.dp(72.0);
    c.fill_round_rect(x, y, w, primary_h, m.dp(13.33), mix(t.pal.card, accent, 0.10));
    c.stroke_round_rect(x, y, w, primary_h, m.dp(13.33), hair, mix(edge, accent, 0.32));
    let icx = x + m.dp(30.0);
    let icy = y + primary_h / 2.0;
    c.fill_circle(icx, icy, m.dp(16.67), accent);
    icons::glyph(&mut c, Icon::Phone, icx, icy, m.dp(18.67), on_accent);
    let ptx = icx + m.dp(27.33);
    c.text_vc(&f.strong, install_title(l, Source::File(Place::Storage)), ptx, y + m.dp(26.0), m.dp(12.0), t.pal.text, None);
    c.text_vc(&f.body, l.pick(storage), ptx, y + m.dp(44.0), m.dp(8.67), t.pal.subtitle, Some(w - m.dp(62.0)));
    widgets::chevron(&mut c, t, x + w - m.dp(22.0), icy, accent);
    out.push(Hit { rect: Rect::new(x, y, w, primary_h), action: from_storage });
    y += primary_h + m.dp(6.67);

    let mgap = m.dp(6.67);
    let mw = (w - mgap) / 2.0;
    let mh = m.dp(68.0);
    // internal storage is drawn above; here the other two ways
    let bx1 = x;
    let bx2 = x + mw + mgap;
    c.fill_round_rect(bx1, y, mw, mh, m.dp(13.33), t.pal.card);
    c.stroke_round_rect(bx1, y, mw, mh, m.dp(13.33), hair, edge);
    c.fill_circle(bx1 + m.dp(21.33), y + m.dp(22.67), m.dp(14.0), mix(t.pal.card, PURPLE, if t.dark { 0.22 } else { 0.13 }));
    icons::glyph(&mut c, Icon::UsbDrive, bx1 + m.dp(21.33), y + m.dp(22.67), m.dp(15.33), PURPLE);
    widgets::chevron(&mut c, t, bx1 + mw - m.dp(14.67), y + m.dp(20.0), t.pal.chevron);
    c.text_vc(&f.strong, install_title(l, Source::File(Place::UsbDrive)), bx1 + m.dp(10.67), y + m.dp(46.67), m.dp(11.33), t.pal.text, Some(mw - m.dp(21.33)));
    c.text_vc(&f.body, l.pick(usb), bx1 + m.dp(10.67), y + m.dp(60.0), m.dp(8.33), t.pal.subtitle, Some(mw - m.dp(21.33)));

    c.fill_round_rect(bx2, y, mw, mh, m.dp(13.33), t.pal.card);
    c.stroke_round_rect(bx2, y, mw, mh, m.dp(13.33), hair, edge);
    c.fill_circle(bx2 + m.dp(21.33), y + m.dp(22.67), m.dp(14.0), mix(t.pal.card, GREEN, if t.dark { 0.22 } else { 0.13 }));
    icons::glyph(&mut c, Icon::Usb, bx2 + m.dp(21.33), y + m.dp(22.67), m.dp(15.33), GREEN);
    widgets::chevron(&mut c, t, bx2 + mw - m.dp(14.67), y + m.dp(20.0), t.pal.chevron);
    c.text_vc(&f.strong, install_title(l, Source::Computer), bx2 + m.dp(10.67), y + m.dp(46.67), m.dp(11.33), t.pal.text, Some(mw - m.dp(21.33)));
    c.text_vc(&f.body, sideload, bx2 + m.dp(10.67), y + m.dp(60.0), m.dp(8.33), t.pal.subtitle, Some(mw - m.dp(21.33)));

    out.push(Hit { rect: Rect::new(bx1, y, mw, mh), action: Action::Open(Screen::Choose(Place::UsbDrive)) });
    out.push(Hit { rect: Rect::new(bx2, y, mw, mh), action: Action::Sideload });
    y += mh + m.dp(9.33);

    if let Some(note) = fmt::snapshot_note(l, &i.snapshot) {
        let row = Row::new(fmt::snapshot(l, &i.snapshot)).icon(ORANGE, Icon::Layers).subtitle(note).trail(Trail::None);
        let snap = widgets::list(&mut c, t, f, y, &[row]);
        y = snap.bottom + m.card_gap;
    }

    // what may be installed: a card whose wrapped body is the page's own wording
    let what = l.pick(match cx.state.dual_boot {
        true => texts::install::WHAT_WITH_SECOND_SYSTEM,
        false => texts::install::WHAT,
    });
    let body_px = m.dp(8.0);
    let text_x = x + m.dp(13.33);
    let max_w = w - m.dp(26.67);
    let lines = widgets::wrap(&c, &f.body, what, body_px, max_w);
    let fmt_h = m.dp(37.0) + lines.len() as f32 * m.dp(13.0);
    let fmt_bg = if t.dark { mix(t.pal.card, Rgba::rgb(0, 0, 0), 0.25) } else { t.pal.card };
    c.fill_round_rect(x, y, w, fmt_h, m.dp(13.33), fmt_bg);
    c.stroke_round_rect(x, y, w, fmt_h, m.dp(13.33), hair, edge);
    c.text_vc(&f.heading, l.pick(texts::install::FORMATS), text_x, y + m.dp(15.33), m.dp(9.33), mix(t.pal.text, t.pal.subtitle, 0.2), None);
    let chip_px = m.dp(6.67);
    let chip_h = m.dp(14.0);
    let mut chip_x = x + w - m.dp(13.33);
    for label in ["SPARSE", "IMG", "ZIP"] {
        let cw = c.text_width(&f.body, label, chip_px) + m.dp(10.0);
        chip_x -= cw;
        c.stroke_round_rect(chip_x, y + m.dp(12.0), cw, chip_h, chip_h / 2.0, hair, accent.with_alpha(170));
        c.text_center(&f.body, label, chip_x + cw / 2.0, y + m.dp(12.0) + chip_h / 2.0, chip_px, accent);
        chip_x -= m.dp(3.33);
    }
    let mut line_y = y + m.dp(34.0);
    for line in &lines {
        c.text_top(&f.body, line, text_x, line_y, body_px, if t.dark { t.pal.text } else { t.pal.info }, None);
        line_y += m.dp(13.0);
    }
    y += fmt_h + m.dp(16.0);

    // ===== options =====
    let opt_label = y + m.dp(12.0);
    c.text_vc(&f.heading, l.pick(texts::common::OPTIONS), x, opt_label, m.dp(9.33), mix(t.pal.text, t.pal.subtitle, 0.2), None);
    y = opt_label + m.dp(12.67);
    let oy = y;
    let oh = m.dp(108.0);
    c.fill_round_rect(x, oy, w, oh, r_card, t.pal.card);
    c.stroke_round_rect(x, oy, w, oh, r_card, hair, edge);
    let sw = m.dp(34.67);
    let sx = x + w - m.dp(13.33) - sw;
    install_switch(&mut c, t, sx, oy + m.dp(20.0), cx.state.check_signature);
    install_switch(&mut c, t, sx, oy + m.dp(74.0), cx.state.merge_after);
    c.fill_rect(x + m.dp(13.33), oy + m.dp(54.0), w - m.dp(26.67), hair, hairline);
    c.text_vc(&f.heading, l.pick(texts::install::VERIFY_SIGNATURES), x + m.dp(13.33), oy + m.dp(16.0), m.dp(10.67), t.pal.text, None);
    c.text_vc(&f.body, l.pick(texts::install::VERIFY_SIGNATURES_NOTE), x + m.dp(13.33), oy + m.dp(30.0), m.dp(8.0), t.pal.subtitle, Some(w - m.dp(62.0)));
    c.text_vc(&f.heading, l.pick(texts::local::MERGE_AFTER), x + m.dp(13.33), oy + m.dp(70.0), m.dp(10.67), t.pal.text, None);
    c.text_vc(&f.body, l.pick(texts::local::MERGE_NOTE), x + m.dp(13.33), oy + m.dp(84.0), m.dp(8.0), t.pal.subtitle, Some(w - m.dp(62.0)));
    out.push(Hit { rect: Rect::new(x, oy, w, m.dp(54.0)), action: Action::Toggle(Switch::Signature) });
    out.push(Hit { rect: Rect::new(x, oy + m.dp(54.0), w, m.dp(54.0)), action: Action::Toggle(Switch::MergeAfter) });
    y = oy + oh;

    if cx.state.recovery_partitions {
        let row = Row::new(l.pick(texts::install::FLASH_SKYWARD_AGAIN)).trail(Trail::Switch(cx.state.keep_recovery));
        let opts = widgets::list(&mut c, t, f, y + t.m.card_gap, &[row]);
        out.extend(hits(&opts.rows, &[Action::Toggle(Switch::KeepRecovery)]));
        y = widgets::footnote(&mut c, t, f, opts.bottom, l.pick(texts::install::FLASH_SKYWARD_AGAIN_NOTE));
    }

    // ===== a backup reminder; tapping it goes to the Backup page =====
    let ry = y + m.dp(10.67);
    let rh = m.dp(48.0);
    c.fill_round_rect(x, ry, w, rh, m.dp(12.0), t.pal.card);
    c.stroke_round_rect(x, ry, w, rh, m.dp(12.0), hair, edge);
    let rcx = x + m.dp(23.33);
    let rcy = ry + rh / 2.0;
    c.fill_circle(rcx, rcy, m.dp(11.33), mix(t.pal.card, accent, 0.18));
    c.text_center(&f.strong, "i", rcx, rcy, m.dp(13.33), accent);
    let rtx = x + m.dp(42.0);
    c.text_vc(&f.heading, l.pick(texts::install::BACKUP_HINT), rtx, ry + m.dp(18.0), m.dp(10.0), t.pal.text, Some(w - m.dp(60.0)));
    c.text_vc(&f.body, l.pick(texts::install::BACKUP_HINT_NOTE), rtx, ry + m.dp(34.67), m.dp(8.0), t.pal.subtitle, Some(w - m.dp(60.0)));
    widgets::chevron(&mut c, t, x + w - m.dp(16.67), rcy, t.pal.chevron);
    out.push(Hit { rect: Rect::new(x, ry, w, rh), action: Action::Open(Screen::Backup) });

    let footer_y = ry + rh + m.dp(42.0);
    c.text_center(&f.body, &format!("Skyward Recovery {VERSION}"), x + w / 2.0, footer_y, m.dp(8.0), t.pal.value);
    let bottom = footer_y + m.dp(10.0);
    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::page::INSTALL), top)
}

/// The switch drawn inside the install options card (whole row is the hit).
fn install_switch(c: &mut Canvas, t: &Theme, x: f32, cy: f32, on: bool) {
    let w = t.m.dp(34.67);
    let h = t.m.dp(18.67);
    let r = h / 2.0;
    c.fill_round_rect(x, cy - r, w, h, r, if on { t.pal.accent } else { mix(t.pal.card, t.pal.text, 0.10) });
    let kr = (h - t.m.dp(4.0)) / 2.0;
    let kx = if on { x + w - r } else { x + r };
    c.fill_circle(kx, cy, kr, Rgba::rgb(255, 255, 255));
}
/// How installing from `source` is named: on the install page, and as the
/// title of the page that installs.
fn install_title(l: Lang, source: Source) -> &'static str {
    use texts::install::title;
    l.pick(match source {
        Source::Computer => title::FROM_COMPUTER,
        Source::File(Place::Storage) => title::FROM_STORAGE,
        Source::File(Place::UsbDrive) => title::FROM_USB_DRIVE,
        Source::Opened { .. } => title::FROM_FILES,
        Source::Asked { security: false } => title::SYSTEM_UPDATE,
        Source::Asked { security: true } => title::SECURITY_UPDATE,
        Source::Rescue => title::RESCUE,
    })
}

/// What a place is called at the top of its folders.
fn place_name(l: Lang, place: Place) -> &'static str {
    l.pick(match place {
        Place::Storage => texts::place::STORAGE,
        Place::UsbDrive => texts::place::USB_DRIVE,
    })
}

/// A one-line card on how things stand.
fn standing<'a>(title: &'a str, color: Rgba, icon: Icon, detail: &'a str) -> Row<'a> {
    Row::new(title).icon(color, icon).subtitle(detail).trail(Trail::None)
}

fn share(done: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (done as f64 / total as f64) as f32
    }
}

fn percent(share: f32) -> u32 {
    (share * 100.0).floor() as u32
}

/// Where an update stands, and the share of its step done when known.
fn update_stage(l: Lang, stage: Option<&Stage>) -> (String, Option<f32>) {
    match stage {
        Some(Stage::Writing { done, total }) => {
            let s = share(*done, *total);
            (texts::installing::update_writing(l, percent(s)), Some(s))
        }
        Some(Stage::Verifying { index, count, partition }) => {
            (texts::installing::update_verifying(l, partition, index + 1, count), Some(*index as f32 / *count as f32))
        }
        Some(Stage::Finishing) => (l.pick(texts::installing::UPDATE_FINISHING).into(), None),
        Some(Stage::Reflashing { done, total }) => (l.pick(texts::installing::REFLASHING).into(), Some(*done as f32 / *total as f32)),
        Some(
            Stage::Resizing | Stage::Flashing { .. } | Stage::Script { .. } | Stage::Signature { .. } | Stage::Allocating { .. } | Stage::Root { .. } | Stage::Storing,
        )
        | None => {
            (l.pick(texts::installing::GETTING_READY).into(), None)
        }
    }
}

/// Where installing a system beside the installed one stands, and the share
/// of its step done when known.
fn system_stage(l: Lang, stage: Option<&Stage>) -> (String, Option<f32>) {
    match stage {
        Some(Stage::Allocating { done, total }) => {
            let s = share(*done, *total);
            (texts::installing::system_allocating(l, percent(s)), Some(s))
        }
        Some(Stage::Root { done, total }) => {
            let s = share(*done, *total);
            let said = match done * 2 <= *total {
                true => texts::installing::system_writing(l, percent(s)),
                false => texts::installing::system_verifying(l, percent(s)),
            };
            (said, Some(s))
        }
        Some(Stage::Storing) => (l.pick(texts::installing::SYSTEM_STORING).into(), None),
        _ => (l.pick(texts::installing::GETTING_READY).into(), None),
    }
}

/// What the card says while an install script runs, and how far it is: the
/// last line the script showed and how far it says it is, then Skyward
/// going back into the recovery partitions it wrote over.
fn script_stage<'a>(l: Lang, stage: Option<&Stage>, said: &'a [String]) -> (&'a str, Option<f32>) {
    let running = l.pick(texts::installing::RUNNING_SCRIPT);
    let last = said.iter().rev().map(|line| line.trim()).find(|line| !line.is_empty()).unwrap_or(running);
    match stage {
        Some(Stage::Reflashing { done, total }) => (l.pick(texts::installing::REFLASHING), Some(*done as f32 / *total as f32)),
        Some(Stage::Script { thousandths }) => (last, Some(f32::from(*thousandths) / 1000.0)),
        _ => (last, None),
    }
}

/// How Skyward went back into the recovery partitions the install wrote
/// over, where it did.
fn reflashed(c: &mut Canvas, cx: &Ctx, y: f32) -> f32 {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    match &cx.state.reflash {
        None => y,
        Some(Reflash::Written(written)) => {
            let said = match written.as_slice() {
                [slot] => texts::installing::reflashed_one(l, slot.letter()),
                [a, b] => texts::installing::reflashed_two(l, a.letter(), b.letter()),
                other => unreachable!("a phone has two slots, and Skyward went back into {other:?}"),
            };
            widgets::footnote(c, t, f, y, &said)
        }
        Some(Reflash::Failed(why)) => {
            let y = widgets::footnote(c, t, f, y, l.pick(texts::installing::REFLASH_FAILED));
            widgets::footnote(c, t, f, y, why)
        }
    }
}

/// What the install script showed, where there is any: its heading, and
/// under it the lines as the page's long list, the last thing on the page.
fn script_output(c: &mut Canvas, cx: &Ctx, y: f32, rows: &mut Option<Rows>) -> f32 {
    let lines = &cx.state.script_output;
    if lines.is_empty() {
        return y;
    }
    let y = widgets::section(c, cx.t, cx.f, y, cx.state.lang.pick(texts::installing::SCRIPT_OUTPUT));
    *rows = Some(Rows { edges: widgets::output_edges(c, cx.t, cx.f, y, lines), action: None });
    y
}

/// The slots an image can be flashed to, each by its letter where the
/// slot the phone runs from is known.
fn pick_title(l: Lang, pick: Pick, current: Option<Slot>) -> String {
    match (pick, current) {
        (Pick::Current, Some(slot)) => texts::flash::current_slot(l, slot.letter()),
        (Pick::Current, None) => l.pick(texts::slot::CURRENT).into(),
        (Pick::Other, Some(slot)) => texts::flash::other_slot(l, slot.other().letter()),
        (Pick::Other, None) => l.pick(texts::flash::OTHER_SLOT_UNNAMED).into(),
        (Pick::Both, _) => l.pick(texts::flash::BOTH_SLOTS).into(),
    }
}

/// Installing a package step by step: receiving what the computer sends
/// with `adb sideload`, or reading the file chosen, then installing it.
/// The four steps an install goes through, and where the install stands:
/// 0 waiting, 1 under way, 2 done.
fn install_steps(l: Lang, s: &State) -> [(&'static str, u8); 4] {
    let labels = [
        l.pick(texts::installing::STEP_CHECK),
        l.pick(texts::installing::STEP_WRITE),
        l.pick(texts::installing::STEP_VERIFY),
        l.pick(texts::installing::STEP_DONE),
    ];
    let now: usize = match &s.install {
        Install::Checking { .. } => 0,
        Install::Updating { stage, .. } => match stage {
            None => 0,
            Some(Stage::Writing { .. }) => 1,
            Some(Stage::Verifying { .. }) => 2,
            Some(Stage::Finishing) => 3,
            _ => 1,
        },
        Install::Flashing { stage, .. } => match stage {
            None => 0,
            Some(Stage::Flashing { done, total }) => {
                if done * 2 < *total {
                    1
                } else {
                    2
                }
            }
            _ => 1,
        },
        Install::Systeming { stage, .. } => match stage {
            None => 0,
            Some(Stage::Verifying { .. }) => 2,
            _ => 1,
        },
        Install::Scripting { stage, .. } => match stage {
            None | Some(Stage::Signature { .. }) => 0,
            _ => 1,
        },
        Install::Wiping => 1,
        _ => 0,
    };
    std::array::from_fn(|i| {
        let state = match i.cmp(&now) {
            std::cmp::Ordering::Less => 2,
            std::cmp::Ordering::Equal => 1,
            std::cmp::Ordering::Greater => 0,
        };
        (labels[i], state)
    })
}

pub fn installing(cx: &Ctx) -> Frame {
    let (t, s) = (cx.t, cx.state);
    // Three screens hold every step but one: an image that tells nothing of
    // where it goes lists every partition of the phone, and is drawn again
    // on a canvas as tall as the page came to.
    let (mut c, mut out, mut rows, mut bottom) = installing_on(cx, long_page(cx));
    if fitted(t, bottom) > c.h {
        (c, out, rows, bottom) = installing_on(cx, sheet(cx, fitted(t, bottom), t.pal.bg));
    }
    let button = Some((widgets::Glyph::Terminal, Action::Open(Screen::Output)));
    Frame { rows, button, ..Frame::new(t, fit(c, t, bottom), out, install_title(s.lang, s.source), t.m.content_top) }
}

/// The installing page drawn on `c`, which is given back with what the page
/// answers to, its long list where it has one, and where its content ends:
/// past the end of `c`, where `c` is too short for it.
fn installing_on(cx: &Ctx, mut c: Canvas) -> (Canvas, Vec<Hit>, Option<Rows>, f32) {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let (mut out, mut rows) = (Vec::new(), None);
    let top = t.m.content_top;
    let computer = s.source == Source::Computer;
    let steps = install_steps(l, s);
    let bottom = match &s.install {
        Install::Idle | Install::Starting | Install::Ending if computer => {
            let to = if s.adb { texts::installing::TO_SIDELOAD } else { texts::installing::TO_SIDELOAD_ADB_OFF };
            let row = standing(l.pick(texts::installing::SWITCHING_USB), GREEN, Icon::Usb, l.pick(to));
            widgets::list(&mut c, t, f, top, &[row]).bottom
        }
        Install::Idle | Install::Starting | Install::Ending if s.source == Source::Rescue => {
            let to = if s.adb { texts::installing::TO_RESCUE } else { texts::installing::TO_RESCUE_ADB_OFF };
            let row = standing(l.pick(texts::installing::SWITCHING_USB), GREEN, Icon::Usb, l.pick(to));
            widgets::list(&mut c, t, f, top, &[row]).bottom
        }
        Install::Idle | Install::Starting | Install::Ending => {
            widgets::list(&mut c, t, f, top, &[Row::new(l.pick(texts::installing::READING_FILE)).icon(GREEN, Icon::Install).trail(Trail::None)]).bottom
        }
        Install::Opening => {
            let opening = Row::new(l.pick(texts::installing::OPENING_DATA)).icon(GREEN, Icon::Lock).trail(Trail::None);
            let y = widgets::list(&mut c, t, f, top, &[opening]).bottom;
            asked_package(&mut c, cx, y)
        }
        Install::Locked(_) => {
            let row = standing(l.pick(texts::installing::CANT_READ_YET), ORANGE, Icon::Lock, l.pick(texts::decrypt::NEEDED));
            let y = widgets::list(&mut c, t, f, top, &[row]).bottom;
            let open = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(texts::page::DECRYPT))]);
            out.extend(hits(&open.rows, &[Action::Open(Screen::Decrypt)]));
            let y = widgets::footnote(&mut c, t, f, open.bottom, l.pick(texts::installing::INSTALLS_ONCE_DECRYPTED));
            asked_package(&mut c, cx, y)
        }
        Install::Waiting if s.source == Source::Rescue => {
            let row = standing(l.pick(texts::installing::WAITING), GREEN, Icon::Usb, l.pick(texts::installing::CONNECT));
            let y = widgets::list(&mut c, t, f, top, &[row]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(texts::installing::RUN_ON_COMPUTER));
            let y = widgets::info_card(&mut c, t, f, y, &[
                (l.pick(texts::installing::RESCUE_INSTALL), l.pick(texts::installing::RESCUE_INSTALL_NOTE).into()),
                ("adb rescue getprop", l.pick(texts::installing::RESCUE_GETPROP_NOTE).into()),
                ("adb rescue wipe userdata", l.pick(texts::installing::RESCUE_WIPE_NOTE).into()),
            ]);
            widgets::footnote(&mut c, t, f, y, l.pick(if s.adb { texts::installing::RESCUE_NOTE } else { texts::installing::RESCUE_NOTE_ADB_OFF }))
        }
        Install::Waiting => {
            let row = standing(l.pick(texts::installing::WAITING), GREEN, Icon::Usb, l.pick(texts::installing::CONNECT));
            let y = widgets::list(&mut c, t, f, top, &[row]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(texts::installing::RUN_ON_COMPUTER));
            let y = widgets::info_card(&mut c, t, f, y, &[(l.pick(texts::installing::SIDELOAD), l.pick(texts::installing::SIDELOAD_FILE_NOTE).into())]);
            widgets::footnote(&mut c, t, f, y, l.pick(if s.adb { texts::installing::SIDELOAD_NOTE } else { texts::installing::SIDELOAD_NOTE_ADB_OFF }))
        }
        Install::Checking { stage: Some(Stage::Signature { done, total }), .. } => {
            let read = share(*done, *total);
            let detail = texts::installing::read(l, percent(read));
            let y = widgets::ring_card(&mut c, t, f, top, l.pick(texts::installing::VERIFYING_SIGNATURE), &detail, Some(read), &steps);
            let note = l.pick(match s.source {
                Source::Computer => texts::installing::CANCEL_ENDS_SIDELOAD,
                Source::Rescue => texts::installing::CANCEL_LEAVES_RESCUE,
                Source::File(Place::Storage) | Source::Opened { drive: false } | Source::Asked { .. } => texts::installing::CANCEL,
                Source::File(Place::UsbDrive) | Source::Opened { drive: true } => texts::installing::CANCEL_KEEP_USB_DRIVE,
            });
            widgets::footnote(&mut c, t, f, y, note)
        }
        Install::Checking { size, .. } => {
            let detail = texts::installing::file_size(l, fmt::bytes(*size));
            let y = widgets::list(&mut c, t, f, top, &[standing(l.pick(texts::installing::READING_FILE), GREEN, Icon::Install, &detail)]).bottom;
            match s.source {
                Source::Computer | Source::Rescue => widgets::footnote(&mut c, t, f, y, l.pick(texts::installing::KEEP_CABLE)),
                Source::File(Place::Storage) | Source::Opened { drive: false } | Source::Asked { .. } => y,
                Source::File(Place::UsbDrive) | Source::Opened { drive: true } => widgets::footnote(&mut c, t, f, y, l.pick(texts::installing::KEEP_USB_DRIVE)),
            }
        }
        Install::Choosing(choice) => {
            let (name, holds) = fmt::image_kind(l, choice.kind);
            let detail = texts::installing::size_and_holds(l, fmt::bytes(choice.size), &holds);
            let y = widgets::list(&mut c, t, f, top, &[standing(name, GREEN, Icon::Install, &detail)]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(texts::flash::PARTITION));
            // Each partition shows the room it has. One the image does not
            // fit in says so in place of what it is for, and is not there
            // to choose.
            let rooms: Vec<String> = choice.partitions.iter().map(|p| fmt::partition_room(l, p)).collect();
            let rows: Vec<Row> = choice
                .partitions
                .iter()
                .zip(&rooms)
                .enumerate()
                .map(|(k, (p, room))| match p.fits {
                    true => Row::new(&p.target.name)
                        .subtitle(fmt::partition_role(l, &p.target))
                        .trail(Trail::CheckValue(room, Some(choice.partition == Some(k)))),
                    false => Row::new(&p.target.name)
                        .subtitle(fmt::partition_short(l, &p.target))
                        .tint(t.pal.placeholder)
                        .trail(Trail::CheckValue(room, None)),
                })
                .collect();
            let parts = widgets::list(&mut c, t, f, y, &rows);
            let fitting = parts.rows.iter().zip(&choice.partitions).enumerate().filter(|(_, (_, p))| p.fits);
            out.extend(fitting.map(|(k, (&rect, _))| Hit { rect, action: Action::FlashPartition(k) }));
            match choice.chosen() {
                // Nothing is there to agree to until a partition is chosen,
                // and nothing at all where the image fits in none of them.
                None => {
                    use texts::flash;
                    let note = l.pick(match (choice.fits(), s.source) {
                        (true, Source::Computer) => flash::CHOOSE_ENDS_SIDELOAD,
                        (true, Source::Rescue) => flash::CHOOSE_LEAVES_RESCUE,
                        (true, Source::File(_) | Source::Opened { .. } | Source::Asked { .. }) => flash::CHOOSE,
                        (false, Source::Computer) => flash::NONE_FITS_ENDS_SIDELOAD,
                        (false, Source::Rescue) => flash::NONE_FITS_LEAVES_RESCUE,
                        (false, Source::File(_) | Source::Opened { .. } | Source::Asked { .. }) => flash::NONE_FITS,
                    });
                    widgets::footnote(&mut c, t, f, parts.bottom, note)
                }
                Some(chosen) => {
                    // A partition the phone has in each slot goes to the
                    // slots picked, and a logical one to the slot the phone
                    // runs from, which is shown with nothing to pick; super
                    // is in no slot.
                    let bottom = match chosen.place {
                        FlashPlace::Slotted => {
                            let y = widgets::section(&mut c, t, f, parts.bottom, l.pick(texts::slot::TITLE));
                            let titles = Pick::ALL.map(|p| pick_title(l, p, i.slot));
                            let rows: Vec<Row> =
                                Pick::ALL.iter().zip(&titles).map(|(p, title)| Row::new(title).trail(Trail::Check(*p == choice.pick))).collect();
                            let picks = widgets::list(&mut c, t, f, y, &rows);
                            out.extend(hits(&picks.rows, &Pick::ALL.map(Action::FlashSlots)));
                            picks.bottom
                        }
                        FlashPlace::Logical => {
                            let y = widgets::section(&mut c, t, f, parts.bottom, l.pick(texts::slot::TITLE));
                            let title = pick_title(l, Pick::Current, i.slot);
                            widgets::list(&mut c, t, f, y, &[Row::new(&title).trail(Trail::Check(true))]).bottom
                        }
                        FlashPlace::Single => parts.bottom,
                    };
                    let (label, danger) = confirm_label(Confirm::Flash, cx.state);
                    let track = widgets::confirm(&mut c, t, f, bottom + t.m.dp(28.0), label, danger, s.confirm);
                    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Flash) });
                    let note = l.pick(match s.source {
                        Source::Computer => texts::flash::OVERWRITES_ENDS_SIDELOAD,
                        Source::Rescue => texts::flash::OVERWRITES_LEAVES_RESCUE,
                        Source::File(_) | Source::Opened { .. } | Source::Asked { .. } => texts::flash::OVERWRITES,
                    });
                    widgets::footnote(&mut c, t, f, track.y + track.h, note)
                }
            }
        }
        Install::Confirming { version, wipe } => {
            use texts::installing::confirm;
            let (title, color, icon, detail, which) = if *wipe {
                let detail = match (version, s.cache_partition) {
                    (Some(v), true) => confirm::version_resets_with_cache(l, v),
                    (Some(v), false) => confirm::version_resets(l, v),
                    (None, true) => l.pick(confirm::UPDATE_RESETS_WITH_CACHE).into(),
                    (None, false) => l.pick(confirm::UPDATE_RESETS).into(),
                };
                (l.pick(confirm::WIPE_NEEDED).to_string(), ORANGE, Icon::Wipe, detail, Confirm::InstallWipe)
            } else {
                let title = match version {
                    Some(v) => confirm::version(l, v),
                    None => l.pick(confirm::UPDATE).into(),
                };
                let detail = match i.slot.map(|s| s.other().letter()) {
                    Some(slot) => confirm::to_slot(l, slot),
                    None => l.pick(confirm::STARTS_AFTER_REBOOT).into(),
                };
                (title, GREEN, Icon::Install, detail, Confirm::Install)
            };
            let y = widgets::list(&mut c, t, f, top, &[standing(&title, color, icon, &detail)]).bottom;
            let (label, danger) = confirm_label(which, cx.state);
            let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(which) });
            widgets::footnote(&mut c, t, f, track.y + track.h, l.pick(texts::installing::CANCEL_WRITES_NOTHING))
        }
        Install::Updating { version, stage, overwriting } => {
            let title = match version {
                Some(v) => texts::installing::named(l, v),
                None => l.pick(texts::installing::UPDATE).into(),
            };
            let (detail, done) = update_stage(l, stage.as_ref());
            let y = widgets::ring_card(&mut c, t, f, top, &title, &detail, done, &steps);
            let until = until_installed(l, s.source);
            let note = match i.slot.map(|s| s.other().letter()) {
                Some(slot) => texts::installing::until_and_slot(l, until, slot),
                None => until.to_string(),
            };
            let y = widgets::footnote(&mut c, t, f, y, &note);
            if *overwriting {
                widgets::footnote(&mut c, t, f, y, l.pick(texts::installing::OVERWRITING))
            } else {
                y
            }
        }
        Install::Flashing { partition, stage } => {
            let (detail, done) = match stage {
                Some(Stage::Flashing { done, total }) => {
                    let s = share(*done, *total);
                    let detail = match done * 2 < *total {
                        true => texts::flash::writing(l, percent(s)),
                        false => texts::flash::verifying(l, percent(s)),
                    };
                    (detail, Some(s))
                }
                _ => (l.pick(texts::installing::GETTING_READY).into(), None),
            };
            let y = widgets::ring_card(&mut c, t, f, top, &texts::flash::flashing(l, partition), &detail, done, &steps);
            let keep = l.pick(match s.source {
                Source::Computer | Source::Rescue => texts::flash::KEEP_CABLE,
                Source::File(Place::Storage) | Source::Opened { drive: false } | Source::Asked { .. } => texts::flash::KEEP_POWER,
                Source::File(Place::UsbDrive) | Source::Opened { drive: true } => texts::flash::KEEP_USB_DRIVE,
            });
            widgets::footnote(&mut c, t, f, y, keep)
        }
        Install::SystemChoosing(choice) => {
            let detail = texts::installing::as_second_system(l, &choice.version);
            let y = widgets::list(&mut c, t, f, top, &[standing(&choice.name, PURPLE, Icon::Systems, &detail)]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(texts::installing::ROOM));
            let sizes: Vec<String> = choice.sizes.iter().map(|&b| fmt::bytes(b)).collect();
            let least = l.pick(texts::installing::LEAST_ROOM);
            let rows: Vec<Row> = sizes
                .iter()
                .enumerate()
                .map(|(k, size)| {
                    let row = Row::new(size).trail(Trail::Check(k == choice.size));
                    if k == 0 { row.subtitle(least) } else { row }
                })
                .collect();
            let list = widgets::list(&mut c, t, f, y, &rows);
            let picks: Vec<Action> = (0..choice.sizes.len()).map(Action::SystemSize).collect();
            out.extend(hits(&list.rows, &picks));
            let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::installing::ROOM_NOTE));
            let (label, danger) = confirm_label(Confirm::InstallSystem, cx.state);
            let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(Confirm::InstallSystem) });
            widgets::footnote(&mut c, t, f, track.y + track.h, l.pick(texts::installing::CANCEL_WRITES_NOTHING))
        }
        Install::Systeming { name, stage } => {
            let (detail, done) = system_stage(l, stage.as_ref());
            let y = widgets::ring_card(&mut c, t, f, top, &texts::installing::named(l, name), &detail, done, &steps);
            widgets::footnote(&mut c, t, f, y, until_installed(l, s.source))
        }
        Install::ConfirmingScript => {
            let name = s.package_name.as_deref().unwrap_or(l.pick(texts::installing::FLASHABLE_ZIP));
            let detail = l.pick(texts::installing::SCRIPT_WARNING);
            let mut y = widgets::list(&mut c, t, f, top, &[standing(name, ORANGE, Icon::Install, detail)]).bottom;
            if let Some(note) = fmt::snapshot_script_note(l, &i.snapshot) {
                y = widgets::footnote(&mut c, t, f, y, note);
            }
            let (label, danger) = confirm_label(Confirm::RunScript, cx.state);
            let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(Confirm::RunScript) });
            widgets::footnote(&mut c, t, f, track.y + track.h, l.pick(texts::installing::CANCEL_RUNS_NOTHING))
        }
        Install::Scripting { stage, .. } => {
            let (detail, done) = script_stage(l, stage.as_ref(), &s.script_output);
            let y = widgets::ring_card(&mut c, t, f, top, l.pick(texts::installing::SCRIPT), detail, done, &steps);
            let y = widgets::footnote(&mut c, t, f, y, until_installed(l, s.source));
            script_output(&mut c, cx, y, &mut rows)
        }
        Install::Wiping => {
            let y = widgets::ring_card(&mut c, t, f, top, l.pick(texts::wipe::WIPING), factory_reset(s), None, &steps);
            widgets::footnote(&mut c, t, f, y, l.pick(texts::wipe::KEEP_POWER))
        }
        Install::Wiped(Ok(())) => {
            let made_anew = l.pick(texts::installing::DATA_MADE_ANEW);
            let y = widgets::list(&mut c, t, f, top, &[standing(l.pick(texts::wipe::WIPED), GREEN, Icon::Wipe, made_anew)]).bottom;
            widgets::footnote(&mut c, t, f, y, l.pick(texts::installing::MORE_COMMANDS))
        }
        Install::Wiped(Err(stop)) => {
            let (what, detail) = fmt::erase_stop(l, stop);
            let mut y = widgets::list(&mut c, t, f, top, &[standing(l.pick(texts::wipe::INCOMPLETE), RED, Icon::Wipe, &what)]).bottom;
            if let Some(d) = detail {
                y = widgets::footnote(&mut c, t, f, y, &d);
            }
            widgets::footnote(&mut c, t, f, y, l.pick(texts::installing::MORE_COMMANDS))
        }
        Install::Finished { outcome, damage } => finished(&mut c, cx, top, outcome, damage.as_ref(), &mut out, &mut rows),
    };
    // A write in progress warns against losing power, and offers the way
    // out that the top back arrow takes.
    let bottom = match &s.install {
        Install::Updating { .. }
        | Install::Flashing { .. }
        | Install::Systeming { .. }
        | Install::Scripting { .. }
        | Install::Wiping => {
            let y = widgets::danger_card(
                &mut c,
                t,
                f,
                bottom + t.m.card_gap,
                l.pick(texts::installing::POWER_TITLE),
                &[l.pick(texts::installing::POWER_ONE), l.pick(texts::installing::POWER_TWO)],
            );
            let r = widgets::button(&mut c, t, f, y + t.m.dp(24.0), l.pick(texts::common::CANCEL));
            out.push(Hit { rect: r, action: Action::Back });
            r.y + r.h
        }
        _ => bottom,
    };
    // What the system asked for says why, where it said.
    let bottom = match (s.source, &s.asked.reason) {
        (Source::Asked { .. }, Some(reason)) => widgets::info_card(&mut c, t, f, bottom + t.m.dp(12.0), &[(l.pick(texts::installing::REASON), reason.clone())]),
        _ => bottom,
    };
    (c, out, rows, bottom)
}

/// The package the system asked for, by the path it gave, at `y`.
fn asked_package(c: &mut Canvas, cx: &Ctx, y: f32) -> f32 {
    let name = cx.state.package_name.clone().unwrap_or_default();
    widgets::info_card(c, cx.t, cx.f, y + cx.t.m.dp(12.0), &[(cx.state.lang.pick(texts::installing::PACKAGE), name)])
}

/// What not to do while a package from `source` is installed.
fn until_installed(l: Lang, source: Source) -> &'static str {
    l.pick(match source {
        Source::Computer | Source::Rescue => texts::installing::UNTIL_KEEP_CABLE,
        Source::File(Place::Storage) | Source::Opened { drive: false } | Source::Asked { .. } => texts::installing::UNTIL_KEEP_POWER,
        Source::File(Place::UsbDrive) | Source::Opened { drive: true } => texts::installing::UNTIL_KEEP_USB_DRIVE,
    })
}

/// How an install ended, and where to go from there: another package from
/// the computer, or back to choose another file.
fn finished(
    c: &mut Canvas,
    cx: &Ctx,
    top: f32,
    outcome: &Outcome,
    damage: Option<&Damage>,
    out: &mut Vec<Hit>,
    rows: &mut Option<Rows>,
) -> f32 {
    let (t, f, source, l) = (cx.t, cx.f, cx.state.source, cx.state.lang);
    let gap = t.m.card_gap;
    use texts::installed;
    let choose_another = installed::CHOOSE_ANOTHER;
    let (again, another) = match source {
        Source::Computer => (Row::new(l.pick(installed::SEND_AGAIN)).icon(GREEN, Icon::Usb), Action::Sideload),
        Source::File(_) | Source::Opened { .. } => (Row::new(l.pick(choose_another)).icon(GREEN, Icon::Folder), Action::Back),
        Source::Asked { .. } => (Row::new(l.pick(choose_another)).icon(GREEN, Icon::Folder), Action::Open(Screen::Install)),
        Source::Rescue => (Row::new(l.pick(installed::LEAVE_RESCUE)).icon(GREEN, Icon::Usb), Action::Back),
    };
    let restart = Row::new(l.pick(installed::REBOOT_TO_SYSTEM)).icon(ORANGE, Icon::Power);
    let done = l.pick(installed::INSTALLED);
    let nothing_written = l.pick(installed::NOTHING_WRITTEN);
    match outcome {
        Outcome::Installed { slot, .. } => {
            let detail = installed::to_slot(l, slot.letter());
            let y = widgets::list(c, t, f, top, &[standing(done, GREEN, Icon::Install, &detail)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[restart]);
            out.extend(hits(&next.rows, &[Action::RebootTo(Target::System)]));
            let y = reflashed(c, cx, next.bottom);
            afterwards_of(c, cx, y, true)
        }
        Outcome::Flashed { partition, slots } => {
            let detail = match slots.as_slice() {
                [] => installed::flashed_whole(l, partition),
                [slot] => installed::flashed_one(l, partition, slot.letter()),
                [a, b] => installed::flashed_two(l, partition, a.letter(), b.letter()),
                other => unreachable!("a phone has two slots, and the image went to {other:?}"),
            };
            let y = widgets::list(c, t, f, top, &[standing(l.pick(installed::FLASHED), GREEN, Icon::Install, &detail)]).bottom;
            let mut rows = vec![restart];
            let mut acts = vec![Action::RebootTo(Target::System)];
            if *partition == "recovery" {
                rows.push(Row::new(l.pick(installed::REBOOT_TO_RECOVERY)).icon(ORANGE, Icon::Power));
                acts.push(Action::RebootTo(Target::Recovery));
            }
            rows.push(again);
            acts.push(another);
            let next = widgets::list(c, t, f, y + gap, &rows);
            out.extend(hits(&next.rows, &acts));
            afterwards_of(c, cx, next.bottom, true)
        }
        Outcome::Ran { .. } => {
            let ran = l.pick(installed::SCRIPT_RAN);
            let y = widgets::list(c, t, f, top, &[standing(done, GREEN, Icon::Install, ran)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[restart, again]);
            out.extend(hits(&next.rows, &[Action::RebootTo(Target::System), another]));
            let y = reflashed(c, cx, next.bottom);
            let y = afterwards_of(c, cx, y, true);
            script_output(c, cx, y, rows)
        }
        Outcome::SystemInstalled { name } => {
            let detail = installed::second_system(l, name);
            let y = widgets::list(c, t, f, top, &[standing(done, GREEN, Icon::Systems, &detail)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[Row::new(l.pick(texts::page::DUAL_BOOT)).icon(PURPLE, Icon::Systems)]);
            out.extend(hits(&next.rows, &[Action::Open(Screen::Systems)]));
            afterwards_of(c, cx, next.bottom, true)
        }
        Outcome::Cancelled => {
            let y = widgets::list(c, t, f, top, &[standing(l.pick(installed::CANCELLED), SLATE, Icon::Install, nothing_written)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[again]);
            out.extend(hits(&next.rows, &[another]));
            next.bottom
        }
        Outcome::Refused(r) => {
            let reason = fmt::refusal(l, r, &cx.info.codename, source, cx.state.zone());
            let y = widgets::list(c, t, f, top, &[standing(l.pick(installed::CANT_INSTALL), ORANGE, Icon::Install, &reason)]).bottom;
            // What the system asked for and did not go in leaves the phone
            // where it was, from which it may go back to the system.
            let (rows, acts) = match source {
                Source::Asked { .. } => (vec![again, restart], vec![another, Action::RebootTo(Target::System)]),
                _ => (vec![again], vec![another]),
            };
            let next = widgets::list(c, t, f, y + gap, &rows);
            out.extend(hits(&next.rows, &acts));
            let y = widgets::footnote(c, t, f, next.bottom, nothing_written);
            afterwards_of(c, cx, y, false)
        }
        Outcome::Failed(failure) => {
            let (what, detail) = fmt::failure(l, failure, source);
            let y = widgets::list(c, t, f, top, &[standing(l.pick(installed::FAILED), RED, Icon::Install, &what)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[again, restart]);
            out.extend(hits(&next.rows, &[another, Action::RebootTo(Target::System)]));
            // The package is sent again, or installed or flashed again.
            let sent = matches!(source, Source::Computer | Source::Rescue);
            let warning = match (damage, sent) {
                (Some(Damage::System), true) => l.pick(installed::damage::SYSTEM_SEND).into(),
                (Some(Damage::System), false) => l.pick(installed::damage::SYSTEM_INSTALL).into(),
                (Some(Damage::Partition(p)), true) => installed::damage::partition_send(l, p),
                (Some(Damage::Partition(p)), false) => installed::damage::partition_flash(l, p),
                (Some(Damage::Script), true) => l.pick(installed::damage::SCRIPT_SEND).into(),
                (Some(Damage::Script), false) => l.pick(installed::damage::SCRIPT_INSTALL).into(),
                (None, _) => l.pick(installed::damage::NONE).to_string(),
            };
            let mut y = widgets::footnote(c, t, f, next.bottom, &warning);
            if let Some(d) = detail {
                y = widgets::footnote(c, t, f, y, &d);
            }
            let y = reflashed(c, cx, y);
            let y = afterwards_of(c, cx, y, false);
            script_output(c, cx, y, rows)
        }
    }
}

/// What comes after an install, where it is not the user's to choose:
/// rescue waits for the computer's next command, and a package the system
/// asked for, once in, has the phone leave on its own.
fn afterwards_of(c: &mut Canvas, cx: &Ctx, y: f32, installed: bool) -> f32 {
    let l = cx.state.lang;
    let leaving = match cx.state.asked.shutdown_after {
        true => texts::installed::leaving::POWER_OFF,
        false => texts::installed::leaving::REBOOT,
    };
    match cx.state.source {
        Source::Rescue => widgets::footnote(c, cx.t, cx.f, y, l.pick(texts::installing::MORE_COMMANDS)),
        Source::Asked { .. } if installed => widgets::footnote(c, cx.t, cx.f, y, l.pick(leaving)),
        _ => y,
    }
}

/// What the wipe page lists of [`WIPES`]: the parts that hold what a user
/// keeps, then the parts the system and the apps make again.
const WIPE_GROUPS: [(Text, &[Wipe]); 2] = [
    (texts::wipe::SINGLE, &[Wipe::AppData, Wipe::Media, Wipe::Modules]),
    (texts::wipe::FREE_SPACE, &[Wipe::AppCaches, Wipe::SystemCaches, Wipe::Art, Wipe::Logs, Wipe::Updates, Wipe::Cache]),
];

/// What a factory reset that keeps nothing erases, as the page that
/// carries one out for rescue tells it.
fn factory_reset(s: &State) -> &'static str {
    s.lang.pick(match s.cache_partition {
        true => texts::wipe::factory_reset::WITH_CACHE,
        false => texts::wipe::factory_reset::WITHOUT_CACHE,
    })
}

/// A choice of the wipe page as it lists it: its title, and exactly what it
/// erases.
fn wipe_row(w: Wipe, s: &State) -> (&'static str, String) {
    use texts::wipe::{part, what};
    let l = s.lang;
    let (title, what): (Text, String) = match w {
        Wipe::Modules => (part::MODULES, l.pick(what::MODULES).into()),
        Wipe::AppData => (part::APP_DATA, l.pick(what::APP_DATA).into()),
        Wipe::Media if s.keeps_backups() => (part::MEDIA, l.pick(what::MEDIA_KEEPING).into()),
        Wipe::Media => (part::MEDIA, l.pick(what::MEDIA).into()),
        Wipe::AppCaches => (part::APP_CACHES, l.pick(what::APP_CACHES).into()),
        Wipe::SystemCaches => (part::SYSTEM_CACHES, l.pick(what::SYSTEM_CACHES).into()),
        Wipe::Art => (part::ART, l.pick(what::ART).into()),
        Wipe::Logs => match s.phone_logs {
            0 => (part::LOGS, l.pick(what::LOGS).into()),
            n => (part::LOGS, what::logs_and_own(l, n as u64)),
        },
        Wipe::Updates => (part::UPDATES, l.pick(what::UPDATES).into()),
        Wipe::Cache => (part::CACHE, l.pick(what::CACHE).into()),
    };
    (l.pick(title), what)
}

/// The red warning card the erase page opens with, above its choices.
fn wipe_warning(cx: &Ctx, c: &mut Canvas, top: f32) -> f32 {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let m = &t.m;
    let (x, w) = (m.margin, m.w as f32 - m.margin * 2.0);
    let h = m.dp(100.0);
    c.fill_round_rect(x, top, w, h, m.card_radius, t.pal.danger_soft);
    let room = w - m.inner * 2.0;
    c.text_top(&f.title, l.pick(texts::wipe::DANGER_TITLE), x + m.inner, top + m.dp(16.0), m.dp(16.0), t.pal.danger, Some(room));
    c.text_top(&f.body, l.pick(texts::wipe::DANGER_ONE), x + m.inner, top + m.dp(46.0), m.sub_px, t.pal.subtitle, Some(room));
    c.text_top(&f.body, l.pick(texts::wipe::DANGER_TWO), x + m.inner, top + m.dp(66.0), m.sub_px, t.pal.subtitle, Some(room));
    top + h
}

/// What to erase: a factory reset, which has a page of its own, or parts
/// on their own, each with what it takes: the parts that hold what a user
/// keeps, then the parts the system and the apps make again, the cache
/// partition among them where the phone has one. A swipe erases the parts
/// chosen.
pub fn wipe(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let chosen = |w: Wipe| s.wipe[WIPES.iter().position(|&x| x == w).expect("every choice is one of WIPES")];
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = wipe_warning(cx, &mut c, top) + t.m.card_gap;
    let reset = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::wipe::RESET)).subtitle(l.pick(texts::wipe::RESET_SUB))]);
    out.extend(hits(&reset.rows, &[Action::Open(Screen::FactoryReset)]));
    let mut y = reset.bottom;
    let (backups, bytes) = s.storage_backups();
    let kept = texts::wipe::backups_kept(l, backups as u64, fmt::bytes(bytes));
    for (title, items) in WIPE_GROUPS {
        let offered = |w: &Wipe| match w {
            Wipe::Cache => s.cache_partition,
            Wipe::Modules => s.sizes.modules,
            _ => true,
        };
        let shown: Vec<Wipe> = items.iter().copied().filter(offered).collect();
        let below = widgets::section(&mut c, t, f, y, l.pick(title));
        let lines: Vec<(&str, String, String)> = shown
            .iter()
            .map(|&w| {
                let (name, sub) = wipe_row(w, s);
                (name, sub, s.wipe_size(w).map(fmt::bytes).unwrap_or_default())
            })
            .collect();
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        for (&w, (name, sub, size)) in shown.iter().zip(&lines) {
            rows.push(Row::new(name).subtitle(sub).trail(Trail::CheckValue(size, Some(chosen(w)))));
            acts.push(Action::WipeItem(w));
            // Wiping internal storage leaves the backups found in it, unless
            // the switch under it is turned off.
            if w == Wipe::Media && backups > 0 {
                rows.push(Row::new(l.pick(texts::wipe::KEEP_BACKUPS)).subtitle(&kept).trail(Trail::Switch(s.keep_backups)));
                acts.push(Action::Toggle(Switch::KeepBackups));
            }
        }
        let list = widgets::list(&mut c, t, f, below, &rows);
        out.extend(hits(&list.rows, &acts));
        y = list.bottom;
    }
    let mut y = widgets::footnote(&mut c, t, f, y, l.pick(texts::wipe::FREES_NOTE));
    y = widgets::footnote(&mut c, t, f, y, l.pick(texts::wipe::NOTE));
    if let (n @ 1.., bytes @ 1..) = s.wipe_chosen() {
        y = widgets::footnote(&mut c, t, f, y, &texts::wipe::chosen(l, n as u64, fmt::bytes(bytes)));
    }
    let (label, danger) = confirm_label(Confirm::Wipe, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Wipe) });
    Frame::new(t, fit(c, t, track.y + track.h), out, l.pick(texts::page::WIPE), top)
}

/// A row of the factory reset page's lists: what it names, what that is,
/// and the room it takes where that is measured.
type ResetRow = (&'static str, Cow<'static, str>, String);

/// What the factory reset the page has set to `keep` erases, in the order
/// it goes.
fn reset_wipes(s: &State, keep: Keep) -> Vec<ResetRow> {
    use texts::reset;
    use texts::wipe::{part, what};
    let l = s.lang;
    let size = |p: Part| s.sizes.of(p).map(fmt::bytes).unwrap_or_default();
    let row = |title: Text, sub: Text, size: String| -> ResetRow { (l.pick(title), l.pick(sub).into(), size) };
    let system = |other: &Other| -> ResetRow { (l.pick(part::SYSTEMS), other.name.clone().into(), size(Part::Systems)) };
    let cache = s.cache_partition.then(|| row(part::CACHE, what::CACHE, String::new()));
    let mut out = Vec::new();
    match keep {
        Keep::Nothing => {
            out.push(row(part::DATA, reset::DATA_SUB, size(Part::Data)));
            out.push(row(part::METADATA, reset::METADATA_SUB, String::new()));
            out.extend(cache);
            out.extend(s.second_system().map(system));
        }
        Keep::Storage | Keep::Backups => {
            out.push(row(part::APPS, reset::APPS_SUB, size(Part::Apps)));
            out.push(row(part::SETTINGS, reset::SETTINGS_SUB, size(Part::Settings)));
            out.push(match keep {
                Keep::Backups => {
                    let rest = s.sizes.of(Part::Media).map(|all| fmt::bytes(all.saturating_sub(s.storage_backups().1)));
                    row(part::STORAGE_REST, reset::FILES_SUB, rest.unwrap_or_default())
                }
                _ => row(part::STORAGE, reset::STORAGE_SUB, size(Part::Storage)),
            });
            if !s.sizes.others.is_empty() {
                out.push(row(reset::OTHERS, reset::OTHERS_SUB, String::new()));
            }
            if s.sizes.modules {
                out.push(row(part::MODULES, reset::MODULES_SUB, String::new()));
            }
            out.extend(s.second_system().filter(|_| !s.keeps_systems()).map(system));
            out.extend(cache);
        }
    }
    out
}

/// What a factory reset that keeps `keep` leaves of what users keep on the
/// phone; with `systems`, the second system too.
fn reset_keeps(s: &State, keep: Keep, systems: bool) -> Vec<ResetRow> {
    use texts::reset;
    use texts::wipe::part;
    let l = s.lang;
    let row = |title: Text, sub: Text| -> ResetRow { (l.pick(title), l.pick(sub).into(), String::new()) };
    let mut out = Vec::new();
    match keep {
        Keep::Storage => out.push(row(part::MEDIA, reset::FILES_SUB)),
        Keep::Backups => {
            // Locked files tell nothing of the backups in them but where
            // they are.
            let (backups, bytes) = s.storage_backups();
            let kept = match backups {
                0 => "Skyward/backups".into(),
                n => texts::wipe::backups_kept(l, n as u64, fmt::bytes(bytes)).into(),
            };
            out.push((l.pick(reset::BACKUPS), kept, String::new()));
        }
        Keep::Nothing => {}
    }
    if keep != Keep::Nothing {
        out.push(row(reset::LOCK, reset::LOCK_SUB));
    }
    if let (true, Some(other)) = (systems, s.second_system()) {
        out.push((l.pick(part::SYSTEMS), other.name.clone().into(), String::new()));
    }
    out
}

/// The rows of one of the factory reset page's lists at `y`, none of them
/// to be tapped, and where the list ends.
fn reset_rows(c: &mut Canvas, t: &Theme, f: &Fonts, y: f32, lines: &[ResetRow]) -> f32 {
    let rows: Vec<Row> = lines
        .iter()
        .map(|(title, sub, size)| {
            let row = Row::new(title).trail(Trail::Text(size));
            if sub.is_empty() { row } else { row.subtitle(sub) }
        })
        .collect();
    widgets::list(c, t, f, y, &rows).bottom
}

/// A factory reset: what it leaves of internal storage, chosen first, and
/// with files kept whether a second system stays; then what stands in its
/// way, what it erases and what it leaves, each as chosen, and a swipe that
/// carries it out.
pub fn reset(cx: &Ctx) -> Frame {
    use texts::reset;
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let storage = l.pick(texts::wipe::part::MEDIA);
    let y = match s.reset_unfinished {
        true => {
            let below = widgets::paragraph(&mut c, t, f, top, l.pick(reset::UNFINISHED));
            widgets::section(&mut c, t, f, below, storage)
        }
        false => widgets::section_first(&mut c, t, f, top, storage),
    };
    let (backups, bytes) = s.storage_backups();
    let kept: Cow<str> = match backups {
        0 => l.pick(reset::KEEP_BACKUPS_SUB).into(),
        n => texts::wipe::backups_kept(l, n as u64, fmt::bytes(bytes)).into(),
    };
    // Keeping the backups alone is offered where there are some, and while
    // locked files leave it unknown.
    let offered = [
        Some((Keep::Storage, reset::KEEP_STORAGE, Cow::from(l.pick(reset::KEEP_STORAGE_SUB)))),
        (backups > 0 || !s.data.storage_open() || s.reset_keep == Some(Keep::Backups)).then_some((Keep::Backups, reset::KEEP_BACKUPS, kept)),
        Some((Keep::Nothing, reset::KEEP_NOTHING, Cow::from(l.pick(reset::KEEP_NOTHING_SUB)))),
    ];
    let mut rows = Vec::new();
    let mut acts = Vec::new();
    for (keep, title, sub) in offered.iter().flatten() {
        rows.push(Row::new(l.pick(*title)).subtitle(sub).trail(Trail::Check(s.reset_keep == Some(*keep))));
        acts.push(Action::ResetKeep(*keep));
    }
    // With files kept, a second system can stay too; erasing the data
    // partition whole takes it either way.
    if let (Some(other), Some(Keep::Storage | Keep::Backups)) = (s.second_system(), s.reset_keep) {
        rows.push(Row::new(l.pick(reset::KEEP_SYSTEMS)).subtitle(&other.name).trail(Trail::Switch(s.keep_systems)));
        acts.push(Action::Toggle(Switch::KeepSystems));
    }
    let choices = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&choices.rows, &acts));
    let mut y = choices.bottom;
    if let Some(hold) = s.reset_hold {
        y = widgets::footnote(&mut c, t, f, y, &fmt::erase_stop(l, &EraseStop::Update(hold)).0);
    }
    if matches!(s.reset_keep, Some(Keep::Storage | Keep::Backups)) && !s.data.storage_open() {
        y = widgets::footnote(&mut c, t, f, y, l.pick(reset::NEEDS_DECRYPT));
        let decrypt = widgets::list(&mut c, t, f, y + t.m.dp(8.0), &[Row::new(l.pick(texts::page::DECRYPT)).trail(Trail::Value(fmt::data(l, &s.data)))]);
        out.extend(hits(&decrypt.rows, &[Action::Open(Screen::Decrypt)]));
        y = decrypt.bottom;
    }
    if let Some(keep) = s.reset_keep {
        let below = widgets::section(&mut c, t, f, y, l.pick(reset::WIPES));
        y = reset_rows(&mut c, t, f, below, &reset_wipes(s, keep));
        let below = widgets::section(&mut c, t, f, y, l.pick(reset::KEEPS));
        let mut keeps = reset_keeps(s, keep, s.keeps_systems());
        keeps.push((l.pick(reset::SYSTEM), "".into(), String::new()));
        y = reset_rows(&mut c, t, f, below, &keeps);
        if keep != Keep::Nothing {
            y = widgets::footnote(&mut c, t, f, y, l.pick(reset::SAME_KEY));
        }
        y = widgets::footnote(&mut c, t, f, y, l.pick(texts::cant_start::CANT_UNDO));
    }
    let (label, danger) = confirm_label(Confirm::FactoryReset, s);
    let track = match s.reset_waits() {
        Some(_) => widgets::confirm_waiting(&mut c, t, f, y + t.m.dp(24.0), label),
        None => widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm),
    };
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::FactoryReset) });
    Frame::new(t, fit(c, t, track.y + track.h), out, l.pick(texts::wipe::RESET), top)
}

/// A page laid out above the on-screen keyboard: where the keyboard's top
/// is, and its keys as touch targets.
fn keyboard_hits(c: &mut Canvas, t: &Theme, f: &Fonts, s: &State, enter: &str, out: &mut Vec<Hit>) -> f32 {
    let top = t.m.h as f32 - widgets::keyboard_height(t);
    let keys = widgets::keyboard(c, t, f, s.lang, top, s.layer, &s.keys_held(), enter);
    out.extend(keys.into_iter().map(|(rect, cap)| Hit { rect, action: Action::Type(cap) }));
    top
}

/// Finding a feature or partition: the field where the title would be, the
/// button that leaves the search beside it, what it finds, and the
/// keyboard.
pub fn search(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = page(cx);
    let mut out = Vec::new();
    let (at, cancel) = widgets::search_layout(t);
    let field = widgets::search_field(&mut c, t, f, at.x, at.w, at.y + at.h / 2.0, &s.search, l.pick(texts::search::HINT));
    widgets::cancel_button(&mut c, t, cancel);
    out.push(Hit { rect: cancel, action: Action::CloseSearch });
    // Under the button that clears it, which is pushed after.
    out.push(Hit { rect: field.text.rect, action: Action::Caret });
    let top = field.field.y + field.field.h + m.dp(12.0);
    let kb_top = m.h as f32 - widgets::keyboard_height(t);
    if s.search.trim().is_empty() {
        widgets::footnote(&mut c, t, f, top, l.pick(texts::search::HOW));
    } else {
        let found = search::find_on(&s.search, l, |screen| s.offers(screen));
        if found.is_empty() {
            let none = texts::search::none(l, s.search.trim());
            widgets::list(&mut c, t, f, top, &[Row::new(&none).trail(Trail::None)]);
        } else {
            let rows: Vec<Row> = found.iter().map(|e| Row::new(l.pick(e.title)).subtitle(l.pick(e.place))).collect();
            let list = widgets::list(&mut c, t, f, top, &rows);
            // The keyboard covers what does not fit above it.
            let shown = list.rows.iter().zip(&found).filter(|(r, _)| r.y + r.h <= kb_top);
            out.extend(shown.map(|(&rect, e)| Hit { rect, action: Action::Open(e.screen) }));
        }
    }
    let find = l.pick(texts::search::SEARCH);
    keyboard_hits(&mut c, t, f, s, find, &mut out);
    if let Some(rect) = field.clear {
        out.push(Hit { rect, action: Action::ClearSearch });
    }
    Frame { back: false, header: false, caret: Some(field.caret), fields: vec![(Action::Caret, field.text)], ..Frame::new(t, c, out, find, 0.0) }
}

/// Backing up: what to take, where it goes, and how.
pub fn backup(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::backup::CONTENTS));
    let system = fmt::snapshot_backup_note(l, &i.snapshot).unwrap_or(l.pick(texts::backup::SYSTEM_HOLDS));
    let (data, media) = match s.data == Data::Open {
        true => (texts::backup::DATA_HOLDS, texts::backup::MEDIA_HOLDS),
        false => (texts::backup::DATA_HOLDS_LOCKED, texts::backup::MEDIA_HOLDS_LOCKED),
    };
    let boot = l.pick(texts::backup::BOOT_HOLDS);
    let modem = l.pick(texts::backup::MODEM_HOLDS);
    let subs = [boot, system, l.pick(data), l.pick(media), modem];
    let rows: Vec<Row> = BACKUP_PARTS
        .iter()
        .zip(subs)
        .enumerate()
        .map(|(k, (name, sub))| Row::new(l.pick(*name)).subtitle(sub).trail(Trail::Check(s.backup[k])))
        .collect();
    let parts = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&parts.rows, &[0, 1, 2, 3, 4].map(Action::BackupPart)));
    let count = s.backup.iter().filter(|&&on| on).count();
    let y = widgets::footnote(&mut c, t, f, parts.bottom, &texts::backup::selected(l, count));
    let y = widgets::section(&mut c, t, f, y, l.pick(texts::backup::SAVE_TO));
    let storage = match (s.data.storage_open(), i.storage.and_then(|storage| storage.free).map(fmt::gb)) {
        (true, Some(free)) => texts::backup::free(l, free),
        (true, None) => l.pick(texts::backup::FREE_UNKNOWN).to_string(),
        (false, _) if s.data == Data::Erased => l.pick(texts::data::ERASED).to_string(),
        (false, _) => l.pick(texts::decrypt::NEEDED).to_string(),
    };
    let usb = l.pick(match &s.usb_drive {
        Some(UsbDrive::Shown) => texts::backup::CONNECTED,
        Some(UsbDrive::Unreadable(_)) => texts::usb_drive::UNREADABLE,
        None => texts::usb_drive::WANTED,
    });
    let places = widgets::list(&mut c, t, f, y, &[
        Row::new(place_name(l, Place::Storage)).subtitle(&storage).trail(Trail::Check(s.backup_to == Place::Storage)),
        Row::new(place_name(l, Place::UsbDrive)).subtitle(usb).trail(Trail::Check(s.backup_to == Place::UsbDrive)),
    ]);
    out.extend(hits(&places.rows, &[Action::BackupTo(Place::Storage), Action::BackupTo(Place::UsbDrive)]));
    let named = name_rows(&mut c, cx, places.bottom, s.backup_name.as_deref(), s.backup_note.as_deref(), &mut out);
    let y = widgets::section(&mut c, t, f, named, l.pick(texts::common::OPTIONS));
    let options = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::backup::COMPRESS)).subtitle(l.pick(texts::backup::COMPRESS_NOTE)).trail(Trail::Switch(s.compress)),
        Row::new(l.pick(texts::backup::VERIFY)).subtitle(l.pick(texts::backup::VERIFY_NOTE)).trail(Trail::Switch(s.verify)),
    ]);
    out.extend(hits(&options.rows, &[Action::Toggle(Switch::Compress), Action::Toggle(Switch::Verify)]));
    let y = widgets::footnote(&mut c, t, f, options.bottom, l.pick(texts::backup::NOTE));
    let (label, danger) = confirm_label(Confirm::Backup, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Backup) });
    Frame::new(t, fit(c, t, track.y + track.h), out, l.pick(texts::page::BACKUP), top)
}

/// A backup's name and note under their heading from `y`, each a row that
/// opens the page they are typed on: what was typed, or that nothing was.
/// Returns where the rows end.
fn name_rows(c: &mut Canvas, cx: &Ctx, y: f32, name: Option<&str>, note: Option<&str>, out: &mut Vec<Hit>) -> f32 {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    use texts::backup::naming as said;
    let y = widgets::section(c, t, f, y, l.pick(said::TITLE));
    let unset = l.pick(said::UNSET);
    let rows = [Row::new(l.pick(said::NAME)).subtitle(name.unwrap_or(unset)), Row::new(l.pick(said::NOTE)).subtitle(note.unwrap_or(unset))];
    let list = widgets::list(c, t, f, y, &rows);
    out.extend(hits(&list.rows, &[Action::NameBackup(BackupField::Name), Action::NameBackup(BackupField::Note)]));
    list.bottom
}

/// A backup's name and note as they are typed, each in a field of its own
/// under its heading, and the keyboard, which types into the field
/// touched.
pub fn backup_name(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let naming = s.naming.as_ref().expect("the page names a backup");
    use texts::backup::naming as said;
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(said::NAME));
    let name = widgets::text_field(&mut c, t, f, y, &naming.name, false);
    let y = widgets::section(&mut c, t, f, name.bottom, l.pick(said::NOTE));
    let note = widgets::text_field(&mut c, t, f, y, &naming.note, false);
    let fields = vec![(Action::TypeIntoBackup(BackupField::Name), name.text), (Action::TypeIntoBackup(BackupField::Note), note.text)];
    out.extend(fields.iter().map(|(action, text)| Hit { rect: text.rect, action: *action }));
    let caret = if naming.field == BackupField::Note { note.caret } else { name.caret };
    widgets::footnote(&mut c, t, f, note.bottom, l.pick(said::HOW));
    keyboard_hits(&mut c, t, f, s, l.pick(texts::common::DONE), &mut out);
    Frame { caret: Some(caret), fields, ..Frame::new(t, c, out, l.pick(said::TITLE), top) }
}

/// The backups found, newest first, to restore one, each by its name or,
/// with none, by when it was made; those that cannot be read are listed
/// after them, to be deleted.
pub fn restore(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let mut y = widgets::section_first(&mut c, t, f, top, l.pick(texts::restore::BACKUPS));
    if s.backups.is_empty() {
        y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::restore::NONE)).trail(Trail::None)]).bottom;
    } else {
        let colors = [t.pal.accent, t.pal.info, Rgba::rgb(255, 138, 61)];
        for (k, b) in s.backups.iter().enumerate() {
            let (title, line1, line2) = match &b.held {
                Ok(h) => {
                    let (title, _) = fmt::backup_row(l, h, place_name(l, b.place), s.zone());
                    let line1 = if h.name.is_some() {
                        fmt::datetime(l, h.made, s.zone())
                    } else {
                        fmt::parts(l, &h.parts)
                    };
                    (title, line1, format!("{} \u{b7} {}", fmt::bytes(h.size), place_name(l, b.place)))
                }
                Err(_) => (
                    b.name.clone(),
                    l.pick(texts::common::UNREADABLE).to_string(),
                    place_name(l, b.place).to_string(),
                ),
            };
            let h = m.dp(96.0);
            let x = m.margin;
            let w = m.w as f32 - m.margin * 2.0;
            c.fill_round_rect(x, y, w, h, m.card_radius, t.pal.card);
            c.fill_round_rect(x + m.dp(14.0), y + m.dp(16.0), m.dp(4.0), h - m.dp(32.0), m.dp(2.0), colors[k % colors.len()]);
            let tx = x + m.dp(34.0);
            let room = Some(w - m.dp(90.0));
            c.text_top(&f.title, &title, tx, y + m.dp(12.0), m.row_title_px, t.pal.text, room);
            c.text_top(&f.body, &line1, tx, y + m.dp(38.0), m.sub_px, t.pal.subtitle, room);
            c.text_top(&f.body, &line2, tx, y + m.dp(58.0), m.sub_px, t.pal.subtitle, room);
            widgets::chevron(&mut c, t, x + w - m.chevron_inset, y + h / 2.0, t.pal.chevron);
            out.push(Hit { rect: Rect::new(x, y, w, h), action: Action::OpenBackup(k) });
            y += h + m.dp(12.0);
        }
        y -= m.dp(12.0);
    }
    let bottom = widgets::footnote(&mut c, t, f, y, l.pick(texts::restore::NOTE));
    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::page::RESTORE), top)
}

/// One backup: when and where it was made, and which of its parts to
/// restore. One made on another phone is not restored here, and one that
/// cannot be read can only be deleted.
pub fn restore_backup(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let (entry, chosen) = s.restore.as_ref().expect("the restore page shows a backup");
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let location = l.pick(texts::common::LOCATION);
    let y = match &entry.held {
        Err(why) => {
            let facts = [(l.pick(texts::restore::FOLDER), entry.name.clone()), (location, place_name(l, entry.place).to_string())];
            let y = widgets::info_card(&mut c, t, f, top, &facts);
            widgets::footnote(&mut c, t, f, y, &texts::restore::unreadable(l, why))
        }
        Ok(held) => {
            let mut facts = vec![
                (l.pick(texts::restore::MADE), fmt::datetime(l, held.made, s.zone())),
                (l.pick(texts::common::SIZE), fmt::bytes(held.size)),
                (location, place_name(l, entry.place).to_string()),
            ];
            if let Some(system) = &held.system {
                facts.push((l.pick(texts::restore::SYSTEM_VERSION), system.clone()));
            }
            if let Some(slot) = held.slot {
                facts.push((l.pick(texts::slot::TITLE), slot.letter().to_string()));
            }
            let y = widgets::info_card(&mut c, t, f, top, &facts);
            let y = name_rows(&mut c, cx, y, held.name.as_deref(), held.note.as_deref(), &mut out);
            if held.device != i.codename {
                widgets::footnote(&mut c, t, f, y, &texts::backup::refused::other_phone(l, &held.device))
            } else {
                let y = widgets::section(&mut c, t, f, y, l.pick(texts::restore::CONTENTS));
                let kept: Vec<usize> = (0..BACKUP_PARTS.len()).filter(|&k| held.parts[k]).collect();
                let rows: Vec<Row> = kept.iter().map(|&k| Row::new(l.pick(BACKUP_PARTS[k])).trail(Trail::Check(chosen[k]))).collect();
                let list = widgets::list(&mut c, t, f, y, &rows);
                out.extend(list.rows.iter().zip(&kept).map(|(&rect, &k)| Hit { rect, action: Action::RestorePart(k) }));
                let mut y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::restore::OVERWRITES));
                if chosen[DATA_PART] {
                    y = widgets::footnote(&mut c, t, f, y, l.pick(texts::restore::DATA_NOTE));
                }
                if chosen[MEDIA_PART] {
                    y = widgets::footnote(&mut c, t, f, y, l.pick(texts::restore::MEDIA_NOTE));
                }
                // The partitions go to the slot the phone runs from, which
                // a backup made from the other slot says.
                if let (Some(was), Some(now)) = (held.slot, i.slot)
                    && was != now
                    && (chosen[0] || chosen[1])
                {
                    y = widgets::footnote(&mut c, t, f, y, &texts::restore::other_slot(l, was.letter(), now.letter()));
                }
                // The boot partitions' vbmeta checks the system's: one of
                // another version without the other may not start.
                if let (Some(was), Some(now)) = (&held.system, &i.os_version)
                    && was != now
                    && chosen[0] != chosen[1]
                {
                    y = widgets::footnote(&mut c, t, f, y, &texts::restore::other_version(l, was, now));
                }
                let (label, danger) = confirm_label(Confirm::Restore, cx.state);
                let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
                out.push(Hit { rect: track, action: Action::Confirm(Confirm::Restore) });
                left_out(&mut c, t, f, l, track.y + track.h, &held.left_out)
            }
        }
    };
    let delete = widgets::list(&mut c, t, f, y + t.m.dp(28.0), &[Row::new(l.pick(texts::restore::DELETE)).tint(t.pal.danger).trail(Trail::None)]);
    out.extend(hits(&delete.rows, &[Action::AskDelete]));
    let mut bottom = delete.bottom;
    if s.asking_delete {
        let y = widgets::footnote(&mut c, t, f, delete.bottom, l.pick(texts::restore::ASK_DELETE));
        let (label, danger) = confirm_label(Confirm::DeleteBackup, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::DeleteBackup) });
        bottom = track.y + track.h;
    }
    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::restore::TITLE), top)
}

/// The share of its pass the part under way has done.
fn part_share(a: &BackupAt) -> f32 {
    if a.of == 0 {
        1.0
    } else {
        share(a.done, a.of).min(1.0)
    }
}

/// How far backing up or restoring has come over all, 0 to 1, and the
/// bytes of the parts the pass under way has gone through, the part under
/// way by its share. Each part counts by its bytes in each pass: a restore
/// checks all its parts first, and a backup checks them last.
fn job_progress(job: &BackupJob, a: &BackupAt) -> (f32, u64) {
    let total: u64 = job.plan.iter().map(|(_, n)| n).sum();
    let before: u64 = job.plan[..a.item].iter().map(|(_, n)| n).sum();
    let passed = before as f64 + f64::from(part_share(a)) * job.plan[a.item].1 as f64;
    let second = job.checks && a.checking != job.restore;
    let passes = if job.checks { 2.0 } else { 1.0 };
    let over = (if second { total as f64 } else { 0.0 } + passed) / (passes * total.max(1) as f64);
    (over as f32, passed as u64)
}

/// What a backup or a restore does to a part as it goes through them:
/// takes it, puts it back, or checks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pass {
    BackUp,
    Restore,
    Verify,
}

impl Pass {
    /// The pass that writes: a restore's, or a backup's.
    fn writing(restore: bool) -> Pass {
        if restore { Pass::Restore } else { Pass::BackUp }
    }

    /// The pass a job is on at `a`.
    fn at(job: &BackupJob, a: &BackupAt) -> Pass {
        if a.checking { Pass::Verify } else { Pass::writing(job.restore) }
    }

    /// Under way: 正在备份, Backing up.
    fn doing(self) -> Text {
        match self {
            Pass::BackUp => texts::backup::job::BACKING_UP,
            Pass::Restore => texts::backup::job::RESTORING,
            Pass::Verify => texts::backup::job::VERIFYING,
        }
    }

    /// Done to a part: 已备份, Backed up.
    fn done(self) -> Text {
        match self {
            Pass::BackUp => texts::backup::job::BACKED_UP,
            Pass::Restore => texts::backup::job::RESTORED,
            Pass::Verify => texts::backup::job::VERIFIED,
        }
    }

    /// Under way on the part `name`: 正在备份 boot.
    fn doing_part(self, l: Lang, name: &str) -> String {
        match self {
            Pass::BackUp => texts::backup::job::backing_up_part(l, name),
            Pass::Restore => texts::backup::job::restoring_part(l, name),
            Pass::Verify => texts::backup::job::verifying_part(l, name),
        }
    }

    /// Under way on a part, `p` hundredths of it done: 正在备份 37%.
    fn doing_share(self, l: Lang, p: u32) -> String {
        match self {
            Pass::BackUp => texts::backup::job::backing_up_share(l, p),
            Pass::Restore => texts::backup::job::restoring_share(l, p),
            Pass::Verify => texts::backup::job::verifying_share(l, p),
        }
    }

    /// How much of the whole is done: 已备份 1.2GB，共 5.0GB.
    fn done_of(self, l: Lang, passed: &str, total: &str) -> String {
        match self {
            Pass::BackUp => texts::backup::job::backed_up_of(l, passed, total),
            Pass::Restore => texts::backup::job::restored_of(l, passed, total),
            Pass::Verify => texts::backup::job::verified_of(l, passed, total),
        }
    }
}

/// Where part `k` of a backup or restore stands, as its row says it.
fn part_state(l: Lang, job: &BackupJob, k: usize) -> String {
    use std::cmp::Ordering;
    use texts::backup::job as said;
    let wrote = Pass::writing(job.restore).done();
    let ended = job.outcome.is_some();
    let a = match (&job.outcome, job.at) {
        (Some(BackupEnd::Saved { .. }), _) => return l.pick(if job.checks { said::VERIFIED } else { wrote }).to_string(),
        (Some(BackupEnd::Restored { .. }), _) => return l.pick(wrote).to_string(),
        (_, None) => return l.pick(if ended { said::NOT_STARTED } else { texts::common::WAITING }).to_string(),
        (_, Some(a)) => a,
    };
    let state = match k.cmp(&a.item) {
        Ordering::Less if a.checking => said::VERIFIED,
        Ordering::Less => wrote,
        Ordering::Equal if ended => texts::common::UNFINISHED,
        Ordering::Equal => return Pass::at(job, &a).doing_share(l, percent(part_share(&a))),
        // Ahead of the pass under way: a backup checks its parts once all
        // are written, and a restore writes them once all are checked.
        Ordering::Greater => match (a.checking, job.restore, ended) {
            (true, false, false) => wrote,
            (true, false, true) => said::NOT_VERIFIED,
            (false, false, false) | (true, true, false) => texts::common::WAITING,
            (false, false, true) => said::NOT_BACKED_UP,
            (false, true, false) => said::VERIFIED,
            (_, true, true) => said::NOT_RESTORED,
        },
    };
    l.pick(state).to_string()
}

/// How many of the entries a backup left out for one reason are listed by
/// where they are; its backup.toml lists them all.
const LEFT_OUT_SHOWN: usize = 5;

/// What of the phone's files a backup left out as it did not read, under
/// its heading: where each is, by why it did not read, with what the
/// system said of one it could not read, then what a restore makes of
/// them. Nothing for a backup that left nothing out.
fn left_out(c: &mut Canvas, t: &Theme, f: &Fonts, l: Lang, y: f32, left_out: &[LeftOut]) -> f32 {
    use texts::backup::left_out as said;
    if left_out.is_empty() {
        return y;
    }
    let mut facts = Vec::new();
    for (kind, label) in [said::NO_KEY, said::CHANGED, said::FAILED].into_iter().enumerate() {
        let of_kind: Vec<&LeftOut> = left_out.iter().filter(|o| o.why.kind() == kind).collect();
        if of_kind.is_empty() {
            continue;
        }
        let mut lines: Vec<String> = of_kind
            .iter()
            .take(LEFT_OUT_SHOWN)
            .map(|o| match &o.why {
                LeftOutWhy::Failed(why) => format!("{}\n{why}", o.path),
                LeftOutWhy::NoKey | LeftOutWhy::Changed => o.path.clone(),
            })
            .collect();
        if of_kind.len() > LEFT_OUT_SHOWN {
            lines.push(said::more(l, (of_kind.len() - LEFT_OUT_SHOWN) as u64));
        }
        facts.push((l.pick(label), lines.join("\n")));
    }
    let y = widgets::section(c, t, f, y, l.pick(said::TITLE));
    let y = widgets::info_card(c, t, f, y, &facts);
    widgets::footnote(c, t, f, y, &said::note(l, left_out.len() as u64))
}

/// Backing up or restoring: how far it has come over all, each part and
/// where it stands, and a way to stop while stopping breaks nothing. Once
/// it has ended, how, and where to go.
pub fn backup_job(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let job = s.backup_job.as_ref().expect("the backup page shows work");
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    use texts::backup::job as said;
    let icon = if job.restore { Icon::Restore } else { Icon::Backup };
    let writing = job.at.is_some_and(|a| !a.checking);
    let mut y = match &job.outcome {
        None => {
            let (title, detail, done) = match job.at {
                Some(a) => {
                    let (over, passed) = job_progress(job, &a);
                    let total = fmt::bytes(job.plan.iter().map(|(_, n)| n).sum());
                    let pass = Pass::at(job, &a);
                    (pass.doing_part(l, &job.plan[a.item].0), pass.done_of(l, &fmt::bytes(passed), &total), over)
                }
                None if job.restore => (l.pick(said::READING).to_string(), l.pick(said::CHECKING).to_string(), 0.0),
                None => (l.pick(texts::installing::GETTING_READY).to_string(), l.pick(said::SIZING).to_string(), 0.0),
            };
            widgets::progress_card(&mut c, t, f, top, &title, &detail, Some(done))
        }
        Some(end) => {
            let gone = l.pick(if job.restore { texts::installed::NOTHING_WRITTEN } else { said::NOTHING_SAVED });
            let failed = l.pick(if job.restore { said::RESTORE_FAILED } else { said::BACKUP_FAILED });
            let (title, color, detail) = match end {
                BackupEnd::Saved { name, .. } => {
                    let saved = match job.place {
                        Place::Storage => said::saved_to_storage(l, name),
                        Place::UsbDrive => said::saved_to_usb_drive(l, name),
                    };
                    (l.pick(said::BACKUP_COMPLETE), GREEN, saved)
                }
                BackupEnd::Restored { .. } => (l.pick(said::RESTORE_COMPLETE), GREEN, l.pick(said::USES_RESTORED).to_string()),
                BackupEnd::Stopped => (l.pick(texts::common::STOPPED), SLATE, gone.to_string()),
                BackupEnd::Refused(r) => {
                    let title = l.pick(if job.restore { said::CANT_RESTORE } else { said::CANT_BACK_UP });
                    (title, ORANGE, fmt::backup_refusal(l, r, job.restore))
                }
                BackupEnd::Failed(_) if job.restore && writing => (failed, RED, l.pick(said::PARTLY_WRITTEN).to_string()),
                BackupEnd::Failed(_) => (failed, RED, gone.to_string()),
            };
            widgets::list(&mut c, t, f, top, &[standing(title, color, icon, &detail)]).bottom
        }
    };
    match &job.outcome {
        None => {
            let note = match (job.restore, job.at, job.place) {
                (false, _, Place::Storage) => said::BACKUP_KEEP_POWER,
                (false, _, Place::UsbDrive) => said::BACKUP_KEEP_USB_DRIVE,
                (true, Some(a), Place::Storage) if !a.checking => said::RESTORE_KEEP_POWER,
                (true, Some(a), Place::UsbDrive) if !a.checking => said::RESTORE_KEEP_USB_DRIVE,
                (true, _, _) => said::NOTHING_UNTIL_VERIFIED,
            };
            y = widgets::footnote(&mut c, t, f, y, l.pick(note));
            // A restore that has begun writing goes on to its end.
            if !(job.restore && writing) {
                let label = l.pick(if job.stopping { texts::common::STOPPING } else { texts::common::STOP });
                let stop = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
                if !job.stopping {
                    out.extend(hits(&stop.rows, &[Action::StopBackup]));
                }
                y = stop.bottom;
            }
        }
        Some(end) => {
            match end {
                BackupEnd::Restored { unmade } if !unmade.is_empty() => {
                    let note = said::users_gone(l, unmade.join(l.pick(texts::list::SEPARATOR)));
                    y = widgets::footnote(&mut c, t, f, y, &note);
                }
                BackupEnd::Failed(why) => y = widgets::footnote(&mut c, t, f, y, why),
                _ => {}
            }
            let (rows, acts): (Vec<Row>, Vec<Action>) = match end {
                BackupEnd::Restored { .. } => (
                    vec![Row::new(l.pick(texts::installed::REBOOT_TO_SYSTEM)).icon(ORANGE, Icon::Power), Row::new(l.pick(texts::common::DONE)).trail(Trail::None)],
                    vec![Action::RebootTo(Target::System), Action::Back],
                ),
                _ => (vec![Row::new(l.pick(texts::common::DONE)).trail(Trail::None)], vec![Action::Back]),
            };
            let next = widgets::list(&mut c, t, f, y + t.m.card_gap, &rows);
            out.extend(hits(&next.rows, &acts));
            y = next.bottom;
            if let BackupEnd::Saved { left_out: out_of_it, .. } = end {
                y = left_out(&mut c, t, f, l, y, out_of_it);
            }
        }
    }
    // The parts come after what can be done, which a long list would push
    // off the screen.
    if !job.plan.is_empty() {
        let heading = l.pick(if job.restore { texts::restore::CONTENTS } else { texts::backup::CONTENTS });
        let y0 = widgets::section(&mut c, t, f, y, heading);
        let states: Vec<String> = (0..job.plan.len()).map(|k| part_state(l, job, k)).collect();
        let rows: Vec<Row> = job.plan.iter().zip(&states).map(|((name, _), state)| Row::new(name).trail(Trail::Text(state))).collect();
        y = widgets::list(&mut c, t, f, y0, &rows).bottom;
    }
    let title = l.pick(match (&job.outcome, job.restore) {
        (None, restore) => Pass::writing(restore).doing(),
        (Some(BackupEnd::Saved { .. }), _) => said::BACKUP_COMPLETE,
        (Some(BackupEnd::Restored { .. }), _) => said::RESTORE_COMPLETE,
        (Some(_), false) => said::BACKUP_INCOMPLETE,
        (Some(_), true) => said::RESTORE_INCOMPLETE,
    });
    Frame { back: job.outcome.is_some(), ..Frame::new(t, fit(c, t, y), out, title, top) }
}

/// Tools for the experienced.
pub fn advanced(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let tools = widgets::list(&mut c, t, f, top, &[
        Row::new(l.pick(texts::page::FILES)).icon(BLUE, Icon::Folder),
        Row::new(l.pick(texts::page::MODULES)).icon(BLUE, Icon::Layers),
        Row::new(l.pick(texts::dataapps::TITLE)).icon(GREEN, Icon::Install),
        Row::new("充电设置").icon(GREEN, Icon::Battery),
        Row::new(l.pick(texts::page::TERMINAL)).icon(SLATE, Icon::Terminal),
        Row::new(l.pick(texts::page::RELABEL)).icon(PURPLE, Icon::Shield),
        Row::new(l.pick(texts::page::FILESYSTEMS)).icon(RED, Icon::Mount),
        Row::new(l.pick(texts::page::LOGS)).icon(ORANGE, Icon::Log),
        Row::new(l.pick(texts::local::OUTPUT_TITLE)).icon(SLATE, Icon::Terminal),
        Row::new(l.pick(texts::root::TITLE)).icon(RED, Icon::Shield).trail(root_value(cx).map_or(Trail::Arrow, Trail::Value)),
        Row::new(l.pick(texts::page::UPDATE)).icon(GREEN, Icon::Layers).trail(Trail::Value(update_value(cx))),
    ]);
    let out = hits(&tools.rows, &[
        Action::Open(Screen::Files),
        Action::Open(Screen::Modules),
        Action::Open(Screen::DataApps),
        Action::Open(Screen::Charge),
        Action::Open(Screen::Terminal),
        Action::Open(Screen::Relabel),
        Action::Open(Screen::Filesystems),
        Action::Open(Screen::Logs),
        Action::Open(Screen::Output),
        Action::Open(Screen::Root),
        Action::Open(Screen::Update),
    ]);
    Frame::new(t, c, out, l.pick(texts::page::ADVANCED), top)
}

/// Giving the data partition's files the SELinux labels the installed
/// system's rules give them: what it does, and a swipe to start it; then
/// how far it has come, a way to stop it, and how it ended.
pub fn relabel(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let title = l.pick(texts::page::RELABEL);
    let Some(job) = &s.relabel else {
        let mut y = widgets::paragraph(&mut c, t, f, top, l.pick(texts::relabel::WHAT));
        let note = match s.data {
            Data::Open | Data::Locked { .. } => None,
            Data::Erased => Some(texts::relabel::DATA_ERASED),
            Data::Closed | Data::Opening | Data::Failed(_) => Some(texts::relabel::OPEN_FIRST),
        };
        if let Some(note) = note {
            y = widgets::footnote(&mut c, t, f, y, l.pick(note));
        }
        let (label, danger) = confirm_label(Confirm::Relabel, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::Relabel) });
        return Frame::new(t, c, out, title, top);
    };
    let repair = Verb::of(&crate::app::PartKind::Repair);
    let heading = match &job.outcome {
        None => repair.going(l),
        Some(JobEnd::Done) => repair.complete(l),
        Some(JobEnd::Stopped) => l.pick(texts::common::STOPPED).into(),
        Some(JobEnd::Failed(_)) => repair.failed(l),
    };
    let detail = match (job.total, job.checked) {
        (0, _) if job.outcome.is_none() => l.pick(texts::installing::GETTING_READY).to_string(),
        (total, checked) => texts::relabel::checked(l, checked, total),
    };
    let y = widgets::progress_card(&mut c, t, f, top, &heading, &detail, Some(share(job.checked, job.total)));
    match &job.outcome {
        None => {
            let label = l.pick(if job.stopping { texts::common::STOPPING } else { texts::common::STOP });
            let stop = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopRelabel]));
            }
        }
        Some(end) => {
            let changed = job.changed;
            let note = match end {
                JobEnd::Done if changed == 0 => l.pick(texts::relabel::NOTHING_NEEDED).to_string(),
                JobEnd::Done => texts::relabel::changed(l, changed),
                JobEnd::Stopped => texts::relabel::stopped(l, changed),
                JobEnd::Failed(why) => texts::relabel::failed(l, why),
            };
            let y = widgets::footnote(&mut c, t, f, y, &note);
            let finish = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(texts::common::DONE)).trail(Trail::None)]);
            out.extend(hits(&finish.rows, &[Action::Back]));
        }
    }
    Frame { back: job.outcome.is_some(), ..Frame::new(t, c, out, title, top) }
}

/// The partitions whose filesystems can be repaired or made afresh as
/// another, each with what it holds and its size.
pub fn filesystems(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::mount::PARTITIONS));
    let bottom = match &s.filesystems {
        None => widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::filesystems::READING)).trail(Trail::None)]).bottom,
        Some(Err(why)) => {
            let y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::mount::UNREADABLE)).trail(Trail::None)]).bottom;
            widgets::footnote(&mut c, t, f, y, why)
        }
        Some(Ok(rows)) if rows.is_empty() => widgets::list(&mut c, t, f, y, &[Row::new(l.pick(texts::filesystems::NONE)).trail(Trail::None)]).bottom,
        Some(Ok(rows)) => {
            let subs: Vec<String> = rows.iter().map(|r| format!("{} · {}", fs_held(l, r, &s.data), fmt::bytes(r.size))).collect();
            let shown: Vec<Row> = rows.iter().zip(&subs).map(|(r, sub)| Row::new(&r.name).subtitle(sub)).collect();
            let list = widgets::list(&mut c, t, f, y, &shown);
            out.extend(hits(&list.rows, &(0..rows.len()).map(Action::OpenFilesystem).collect::<Vec<_>>()));
            widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::filesystems::NOTE))
        }
    };
    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::page::FILESYSTEMS), top)
}

/// What a partition holds, as its row and page name it: the data
/// partition's is read only once it is open, and until then the row says
/// where it stands, as the home page does.
fn fs_held(l: Lang, row: &FsRow, data: &Data) -> String {
    match (&row.filesystem, row.name == DATA_PARTITION) {
        (Some(filesystem), _) => filesystem.clone(),
        (None, true) => fmt::data(l, data).into(),
        (None, false) => l.pick(texts::filesystems::UNRECOGNIZED).into(),
    }
}

/// One partition: what it holds, what can be done to it, and a swipe to do
/// what is chosen.
pub fn filesystem(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let Some(Ok(rows)) = &s.filesystems else { unreachable!("a partition's page opens from the list read") };
    let row = &rows[s.fs_chosen];
    let data = row.name == DATA_PARTITION;
    let facts = [
        (l.pick(texts::filesystems::MOUNT_POINT), row.mount_point.clone()),
        (l.pick(texts::filesystems::FILESYSTEM), fs_held(l, row, &s.data)),
        (l.pick(texts::common::SIZE), fmt::bytes(row.size)),
    ];
    let y = widgets::info_card(&mut c, t, f, top, &facts);
    let y = widgets::section(&mut c, t, f, y, l.pick(texts::common::ACTIONS));
    let chosen = |action: &FsAction| s.fs_action == *action;
    let remakes: Vec<String> = row.others.iter().map(|fs| texts::filesystems::change_to(l, fs)).collect();
    let made: Vec<String> = row.others.iter().map(|_| remade(row, s)).collect();
    let repair = Row::new(l.pick(texts::filesystems::REPAIR))
        .subtitle(l.pick(texts::filesystems::REPAIR_NOTE))
        .trail(Trail::Check(chosen(&FsAction::Repair)));
    let mut shown = vec![repair];
    let mut actions = vec![Action::ChooseFs(FsChoice::Repair)];
    for (k, fs) in row.others.iter().enumerate() {
        shown.push(Row::new(&remakes[k]).subtitle(&made[k]).trail(Trail::Check(chosen(&FsAction::Remake(fs.clone())))));
        actions.push(Action::ChooseFs(FsChoice::Remake(k)));
    }
    let list = widgets::list(&mut c, t, f, y, &shown);
    out.extend(hits(&list.rows, &actions));
    let mut y = list.bottom;
    if row.others.is_empty() {
        y = widgets::footnote(&mut c, t, f, y, l.pick(texts::filesystems::CANT_CHANGE));
    }
    if data {
        y = widgets::footnote(&mut c, t, f, y, l.pick(texts::filesystems::DATA_CLOSES));
    }
    if !row.others.is_empty() {
        y = widgets::footnote(&mut c, t, f, y, l.pick(texts::filesystems::CANT_UNDO));
    }
    let (label, danger) = confirm_label(Confirm::Filesystem, s);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Filesystem) });
    Frame::new(t, fit(c, t, track.y + track.h), out, partition_title(l, &row.name), top)
}

/// The title of the page of a partition the filesystem page lists.
fn partition_title(l: Lang, name: &str) -> &'static str {
    l.pick(match name {
        DATA_PARTITION => texts::wipe::part::DATA,
        "metadata" => texts::wipe::part::METADATA,
        "cache" => texts::wipe::part::CACHE,
        _ => texts::flash::PARTITION,
    })
}

/// What making `row` afresh as another filesystem erases: the data
/// partition goes as a factory reset goes, with /metadata and the cache
/// partition beside it.
fn remade(row: &FsRow, s: &State) -> String {
    match (row.name == DATA_PARTITION, s.cache_partition) {
        (true, true) => s.lang.pick(texts::filesystems::FORMATS_DATA_AND_CACHE).into(),
        (true, false) => s.lang.pick(texts::filesystems::FORMATS_DATA).into(),
        (false, _) => texts::filesystems::formats(s.lang, &row.name),
    }
}

/// Work on whole partitions: each partition and where it stands, what the
/// program said of the last, and once it has ended, how. What the system
/// asked for leaves on its own once it went through every partition, and
/// offers where to go otherwise; what the user chose goes back to its page.
pub fn part_work(cx: &Ctx) -> Frame {
    use crate::app::{ItemEnd, ItemState, PartKind};
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let work = s.part_work.as_ref().expect("the page of partition work shows work");
    let mut c = long_page(cx);
    let (mut out, mut rows) = (Vec::new(), None);
    let top = t.m.content_top;
    let verb = Verb::of(&work.kind);
    // Work on one partition fails; work through several may get partway.
    let (title, several) = match &work.kind {
        PartKind::Disable => (texts::parts::title::WIPE, true),
        PartKind::Unshare => (texts::parts::title::UNSHARE, true),
        PartKind::Repair => (texts::parts::title::REPAIR, false),
        PartKind::Remake(_) => (texts::parts::title::FORMAT, false),
    };
    let failed = |state: &ItemState| matches!(state, ItemState::Ended(ItemEnd::Failed(_)));
    let short = matches!(work.outcome, Some(Err(_))) || work.items.iter().any(|(_, state)| failed(state));
    let heading = match (&work.outcome, short, several) {
        (None, _, _) => verb.going(l),
        (Some(_), false, _) => verb.complete(l),
        (Some(_), true, true) => verb.incomplete(l),
        (Some(_), true, false) => verb.failed(l),
    };
    let mut y = widgets::section_first(&mut c, t, f, top, &heading);
    if !work.items.is_empty() {
        let states: Vec<String> = work
            .items
            .iter()
            .map(|(_, state)| match state {
                ItemState::Waiting if work.outcome.is_some() => verb.not_done(l),
                ItemState::Waiting => l.pick(texts::common::WAITING).into(),
                ItemState::Working => verb.going(l),
                ItemState::Ended(end) => fmt::item_end(l, end, verb),
            })
            .collect();
        let held: Vec<Option<&str>> = work
            .items
            .iter()
            .map(|(_, state)| match state {
                ItemState::Ended(ItemEnd::NotShared(fs)) if !fs.is_empty() => Some(fs.as_str()),
                _ => None,
            })
            .collect();
        let shown: Vec<Row> = work
            .items
            .iter()
            .zip(&states)
            .zip(&held)
            .map(|(((name, _), state), held)| {
                let row = Row::new(name).trail(Trail::Text(state));
                match held {
                    Some(fs) => row.subtitle(fs),
                    None => row,
                }
            })
            .collect();
        y = widgets::list(&mut c, t, f, y, &shown).bottom;
    }
    let leaving = match s.asked.shutdown_after {
        true => texts::parts::leaving::POWER_OFF,
        false => texts::parts::leaving::REBOOT,
    };
    let mut notes: Vec<String> = Vec::new();
    match &work.outcome {
        None if work.asked => notes.push(l.pick(leaving).into()),
        None => notes.push(verb.hold_on(l)),
        Some(Err(stop)) => {
            let (what, detail) = fmt::part_stop(l, stop, &cx.info.codename);
            notes.push(what);
            notes.extend(detail);
        }
        Some(Ok(())) => {}
    }
    for (name, state) in &work.items {
        if let ItemState::Ended(ItemEnd::Failed(Some(why))) = state {
            notes.push(texts::common::with_reason(l, verb.failed_on(l, name), why));
        }
    }
    for note in &notes {
        y = widgets::footnote(&mut c, t, f, y, note);
    }
    if let (true, Some(reason)) = (work.asked, &s.asked.reason) {
        y = widgets::info_card(&mut c, t, f, y + t.m.dp(12.0), &[(l.pick(texts::installing::REASON), reason.clone())]);
    }
    match (&work.outcome, work.asked) {
        (None, _) => {}
        (Some(_), true) if !short => {}
        // The system's work ran without the slot's partitions, which going
        // on in the recovery brings up first, as leaving fastboot does.
        (Some(_), true) => {
            let below = widgets::section(&mut c, t, f, y, l.pick(texts::common::ACTIONS));
            let rows: Vec<Row> = AFTERWARDS.iter().map(|&(title, _)| Row::new(l.pick(title)).trail(Trail::None)).collect();
            let actions = AFTERWARDS.map(|(_, action)| if action == Action::Dismiss { Action::EnterRecovery } else { action });
            let choices = widgets::list(&mut c, t, f, below, &rows);
            out.extend(hits(&choices.rows, &actions));
            y = choices.bottom;
        }
        (Some(_), false) => {
            let finish = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(texts::common::DONE)).trail(Trail::None)]);
            out.extend(hits(&finish.rows, &[Action::Back]));
            y = finish.bottom;
        }
    }
    if !work.output.is_empty() {
        let below = widgets::section(&mut c, t, f, y, l.pick(texts::parts::OUTPUT));
        rows = Some(Rows { edges: widgets::output_edges(&c, t, f, below, &work.output), action: None });
        y = below;
    }
    let back = work.outcome.is_some() && !work.asked;
    Frame { rows, back, ..Frame::new(t, fit(c, t, y), out, l.pick(title), top) }
}

/// The system on the phone now; the newest system the phone maker's
/// server knows, and downloading its full package to install it; and
/// where an update the system installed stands, merging it into the slot it
/// went to: how far a merge under way has come, and a swipe to merge one
/// that waits there for the system to start it.
pub fn update(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    if let Standing::Merging(done) = s.update {
        let share = done as f32;
        let detail = texts::common::share_done(l, percent(share));
        let y = widgets::progress_card(&mut c, t, f, top, l.pick(texts::snapshot::MERGING), &detail, Some(share));
        let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::update::MERGING_NOTE));
        return Frame::new(t, fit(c, t, y), out, l.pick(texts::page::UPDATE), top);
    }
    let mut y = top;
    if let Some(v) = &i.os_version {
        y = widgets::section_first(&mut c, t, f, y, l.pick(texts::common::THIS_PHONE));
        y = widgets::info_card(&mut c, t, f, y, &[(l.pick(texts::update::CURRENT_VERSION), v.clone())]);
    }
    if s.update_server {
        let online_update = l.pick(texts::update::ONLINE);
        y = if y == top { widgets::section_first(&mut c, t, f, y, online_update) } else { widgets::section(&mut c, t, f, y, online_update) };
        y = online(&mut c, cx, y, &mut out);
    }
    let next = match &s.boot_slots {
        Some(Ok(slots)) => Some(slots.active),
        _ => None,
    };
    let (title, detail) = fmt::update(l, &s.update, next);
    let color = match s.update {
        Standing::None => SLATE,
        Standing::Merged => GREEN,
        Standing::Failed(_) | Standing::Unknown => RED,
        _ => ORANGE,
    };
    let mut row = Row::new(title).icon(color, Icon::Layers).trail(Trail::None);
    if let Some(detail) = &detail {
        row = row.subtitle(detail);
    }
    let merging = l.pick(texts::update::MERGING);
    y = if y == top { widgets::section_first(&mut c, t, f, y, merging) } else { widgets::section(&mut c, t, f, y, merging) };
    y = widgets::list(&mut c, t, f, y, &[row]).bottom;
    if s.update == Standing::Waiting {
        let (label, danger) = confirm_label(Confirm::Merge, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::Merge) });
        y = widgets::footnote(&mut c, t, f, track.y + track.h, l.pick(texts::update::CANT_GO_BACK));
    }
    Frame::new(t, fit(c, t, y), out, l.pick(texts::page::UPDATE), top)
}

/// Asking the update server for the newest system, then its full package:
/// downloading it, how far that has come, and installing it once it is
/// whole; then what to note before installing it.
fn online(c: &mut Canvas, cx: &Ctx, y: f32, out: &mut Vec<Hit>) -> f32 {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let release = match &s.check {
        Check::Asking => return widgets::list(c, t, f, y, &[Row::new(l.pick(texts::update::CHECKING)).trail(Trail::None)]).bottom,
        Check::Answered(Some(r)) => r,
        other => {
            let mut row = Row::new(l.pick(texts::update::CHECK));
            if !s.online() {
                row = row.subtitle(l.pick(texts::update::WLAN_FIRST));
            }
            let check = widgets::list(c, t, f, y, &[row]);
            out.extend(hits(&check.rows, &[Action::CheckUpdate]));
            return match other {
                Check::Failed(why) => widgets::footnote(c, t, f, check.bottom, &fmt::unanswered(l, why)),
                Check::Answered(None) => widgets::footnote(c, t, f, check.bottom, l.pick(texts::update::NONE_KNOWN)),
                _ => check.bottom,
            };
        }
    };
    let newer = i.os_version.as_deref() != Some(release.version.as_str());
    let title = if newer { texts::update::new_version_named(l, &release.version) } else { l.pick(texts::update::UP_TO_DATE).to_string() };
    let size = match release.length {
        Some(length) => fmt::file_size(length),
        None => fmt::package_size(&release.size),
    };
    let package = texts::update::full_package(l, size);
    let mut y = widgets::list(c, t, f, y, &[Row::new(&title).icon(GREEN, Icon::Layers).subtitle(&package).trail(Trail::None)]).bottom;
    match (&s.download, s.have) {
        (Some(job), _) if job.outcome.is_none() => {
            let (heading, detail, share) = match job.progress {
                _ if job.waiting => waiting(l, job.progress),
                None => (l.pick(texts::installing::GETTING_READY), String::new(), None),
                Some(p) => downloaded(l, p, job.rate),
            };
            y = widgets::progress_card(c, t, f, y + t.m.card_gap, heading, &detail, share);
            let label = l.pick(if job.stopping { texts::update::PAUSING } else { texts::update::PAUSE });
            let stop = widgets::list(c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopDownload]));
            }
            y = stop.bottom;
        }
        (_, Have::Whole(_)) => {
            let row = Row::new(l.pick(texts::page::INSTALL)).subtitle(l.pick(texts::update::DOWNLOADED_TO_STORAGE));
            let install = widgets::list(c, t, f, y + t.m.card_gap, &[row]);
            out.extend(hits(&install.rows, &[Action::InstallDownloaded]));
            y = install.bottom;
        }
        (job, have) => {
            match job.as_ref().and_then(|j| j.outcome.as_ref()) {
                Some(DownloadEnd::Failed(why)) => y = widgets::footnote(c, t, f, y, &fmt::download_failure(l, why)),
                Some(DownloadEnd::Stopped) => y = widgets::footnote(c, t, f, y, l.pick(texts::update::PAUSED)),
                _ => {}
            }
            let title = l.pick(if matches!(have, Have::Part(_)) { texts::update::RESUME } else { texts::update::DOWNLOAD });
            let had = match have {
                Have::Part(done) => Some(texts::update::downloaded(l, fmt::file_size(done))),
                _ => None,
            };
            let sub = if !s.data.storage_open() {
                Some(l.pick(texts::decrypt::NEEDED))
            } else if !s.online() {
                Some(l.pick(texts::update::WLAN_FIRST))
            } else {
                had.as_deref()
            };
            let row = Row::new(title);
            let download = widgets::list(c, t, f, y + t.m.card_gap, &[sub.map_or(row, |sub| row.subtitle(sub))]);
            out.extend(hits(&download.rows, &[Action::Download]));
            y = download.bottom;
        }
    }
    let saved = texts::update::saved_in(l, DOWNLOADS);
    let points = [l.pick(texts::update::KEEPS_DATA), saved.as_str(), l.pick(texts::update::RESUMABLE), l.pick(texts::update::OPTIMIZES)];
    widgets::notes(c, t, f, y + t.m.card_gap, l.pick(texts::common::NOTES), &points)
}

/// What a progress card says of a download, and the share of it done:
/// what an earlier download left being checked, or the rest coming at
/// `rate` bytes a second.
fn downloaded(l: Lang, progress: Progress, rate: u64) -> (&'static str, String, Option<f32>) {
    match progress {
        Progress::Checking { done, total } => (l.pick(texts::update::CHECKING_PART), format!("{} / {}", fmt::file_size(done), fmt::file_size(total)), Some(share(done, total))),
        Progress::Downloading { done, total } => (
            l.pick(texts::update::DOWNLOADING),
            format!("{} / {} · {}/s", fmt::file_size(done), fmt::file_size(total), fmt::file_size(rate)),
            Some(share(done, total)),
        ),
    }
}

/// What a progress card says of a download that waits for a network that
/// reaches the internet: how far it had come, where that is known.
fn waiting(l: Lang, progress: Option<Progress>) -> (&'static str, String, Option<f32>) {
    let heading = l.pick(texts::update::WAITING_NETWORK);
    match progress {
        Some(Progress::Downloading { done, total }) => (heading, format!("{} / {}", fmt::file_size(done), fmt::file_size(total)), Some(share(done, total))),
        Some(Progress::Checking { .. }) | None => (heading, String::new(), None),
    }
}

/// Skyward's own update: the build running now; Skyward's newest release
/// on GitHub, and updating to it; then what to note before updating.
pub fn skyward_update(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::common::THIS_PHONE));
    let y = widgets::info_card(&mut c, t, f, y, &[(l.pick(texts::update::CURRENT_VERSION), VERSION.to_string())]);
    let y = widgets::section(&mut c, t, f, y, l.pick(texts::update::ONLINE));
    let y = skyward_online(&mut c, cx, y, &mut out);
    let points = [l.pick(texts::skyward_update::FROM_GITHUB), l.pick(texts::skyward_update::BOTH_SLOTS), l.pick(texts::skyward_update::REBOOT_TO_USE)];
    let y = widgets::notes(&mut c, t, f, y + t.m.card_gap, l.pick(texts::common::NOTES), &points);
    Frame::new(t, fit(c, t, y), out, l.pick(texts::page::SKYWARD_UPDATE), top)
}

/// Asking GitHub for Skyward's newest release, then updating to it: its
/// build for the phone downloaded and written into the recovery partitions,
/// how far that has come, and how it ended.
fn skyward_online(c: &mut Canvas, cx: &Ctx, y: f32, out: &mut Vec<Hit>) -> f32 {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let gap = t.m.card_gap;
    let newest = match &s.skyward_check {
        SkywardCheck::Asking => return widgets::list(c, t, f, y, &[Row::new(l.pick(texts::update::CHECKING)).trail(Trail::None)]).bottom,
        SkywardCheck::Answered(n) => n,
        other => {
            let mut row = Row::new(l.pick(texts::update::CHECK));
            if !s.online() {
                row = row.subtitle(l.pick(texts::update::WLAN_FIRST));
            }
            let check = widgets::list(c, t, f, y, &[row]);
            out.extend(hits(&check.rows, &[Action::CheckSkyward]));
            return match other {
                SkywardCheck::Failed(why) => widgets::footnote(c, t, f, check.bottom, &fmt::unanswered(l, why)),
                _ => check.bottom,
            };
        }
    };
    let version = &newest.version;
    let (title, detail) = match (newest.newer, &newest.build) {
        (true, Some(build)) => (texts::update::new_version_named(l, version), texts::skyward_update::package(l, fmt::file_size(build.size))),
        (true, None) => (texts::update::new_version_named(l, version), l.pick(texts::skyward_update::NO_PACKAGE).to_string()),
        (false, _) => (l.pick(texts::update::UP_TO_DATE).to_string(), texts::skyward_update::newest_is(l, version)),
    };
    let y = widgets::list(c, t, f, y, &[Row::new(&title).icon(GREEN, Icon::Install).subtitle(&detail).trail(Trail::None)]).bottom;
    if !newest.newer || newest.build.is_none() {
        return y;
    }
    match &s.skyward_job {
        Some(job) if job.outcome.is_none() => {
            let (heading, detail, share) = match job.stage {
                None if job.waiting => waiting(l, None),
                Some(SkywardStage::Download(p)) if job.waiting => waiting(l, Some(p)),
                None => (l.pick(texts::installing::GETTING_READY), String::new(), None),
                Some(SkywardStage::Download(p)) => downloaded(l, p, job.rate),
                Some(SkywardStage::Write { done, total }) => {
                    let part = share(done, total);
                    (l.pick(texts::skyward_update::WRITING), texts::common::share_done(l, percent(part)), Some(part))
                }
            };
            let y = widgets::progress_card(c, t, f, y + gap, heading, &detail, share);
            if matches!(job.stage, Some(SkywardStage::Write { .. })) {
                return widgets::footnote(c, t, f, y, l.pick(texts::skyward_update::KEEP_POWER));
            }
            let stop = widgets::list(c, t, f, y + gap, &[Row::new(l.pick(if job.stopping { texts::common::STOPPING } else { texts::common::STOP })).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopSkywardUpdate]));
            }
            stop.bottom
        }
        Some(SkywardJob { outcome: Some(SkywardEnd::Updated(slots)), .. }) => {
            let detail = match slots.as_slice() {
                [slot] => texts::skyward_update::in_one(l, version, slot.letter()),
                [a, b] => texts::skyward_update::in_two(l, version, a.letter(), b.letter()),
                other => unreachable!("a phone has two slots, and Skyward went into {other:?}"),
            };
            let y = widgets::list(c, t, f, y + gap, &[standing(l.pick(texts::skyward_update::SUCCEEDED), GREEN, Icon::Install, &detail)]).bottom;
            let restart = widgets::list(c, t, f, y + gap, &[Row::new(l.pick(texts::installed::REBOOT_TO_RECOVERY)).icon(ORANGE, Icon::Power)]);
            out.extend(hits(&restart.rows, &[Action::RebootTo(Target::Recovery)]));
            restart.bottom
        }
        job => {
            let mut y = y;
            match job.as_ref().and_then(|j| j.outcome.as_ref()) {
                Some(SkywardEnd::Stopped) => y = widgets::footnote(c, t, f, y, l.pick(texts::skyward_update::STOPPED)),
                Some(SkywardEnd::LowCharge { level, charging }) => y = widgets::footnote(c, t, f, y, &fmt::low_charge(l, *level, *charging)),
                Some(SkywardEnd::Download(why)) => y = widgets::footnote(c, t, f, y, &fmt::skyward_download_failure(l, why)),
                Some(SkywardEnd::NotWritten(why)) => {
                    y = widgets::footnote(c, t, f, y, l.pick(texts::skyward_update::NOT_WRITTEN));
                    y = widgets::footnote(c, t, f, y, why);
                }
                Some(SkywardEnd::WriteFailed(slots, why)) => {
                    let warning = match slots.as_slice() {
                        [slot] => texts::skyward_update::partly_one(l, slot.letter()),
                        [a, b] => texts::skyward_update::partly_two(l, a.letter(), b.letter()),
                        other => unreachable!("a phone has two slots, and Skyward was written to {other:?}"),
                    };
                    y = widgets::footnote(c, t, f, y, &warning);
                    y = widgets::footnote(c, t, f, y, why);
                }
                Some(SkywardEnd::Updated(_)) => unreachable!("an update that went in shows how it did"),
                None => {}
            }
            let mut row = Row::new(l.pick(texts::skyward_update::DOWNLOAD_AND_UPDATE));
            if !s.online() {
                row = row.subtitle(l.pick(texts::update::WLAN_FIRST));
            }
            let update = widgets::list(c, t, f, y + gap, &[row]);
            out.extend(hits(&update.rows, &[Action::UpdateSkyward]));
            update.bottom
        }
    }
}

/// The WLAN switch; then the network chosen and how joining it goes, and
/// the networks in range, strongest first.
pub fn wlan(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let w = s.wlan.as_ref().expect("the WLAN page shows on a phone whose WLAN is brought up");
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let on = !matches!(w.power, Power::Off | Power::Failed(_));
    let switch = widgets::list(&mut c, t, f, top, &[Row::new(l.pick(texts::page::WLAN)).trail(Trail::Switch(on))]);
    out.extend(hits(&switch.rows, &[Action::Toggle(Switch::Wlan)]));
    let mut y = switch.bottom;
    match &w.power {
        Power::Off => y = widgets::footnote(&mut c, t, f, y, l.pick(texts::wlan::TURN_ON_NOTE)),
        Power::Failed(why) => y = widgets::footnote(&mut c, t, f, y, &texts::wlan::cant_turn_on(l, why)),
        Power::Starting => y = widgets::footnote(&mut c, t, f, y, l.pick(texts::wlan::TURNING_ON_WLAN)),
        Power::On => {
            let locked = |s: Security| !matches!(s, Security::Open | Security::Owe);
            // The network chosen stands out in the accent, as the stock
            // page shows the one it is on.
            if let Some(j) = &w.joined {
                let found = w.networks.iter().find(|n| n.ssid == j.ssid);
                let (signal, bands) = match (&j.stage, found) {
                    (Joining::Connected(link), found) => (Some(link.signal), found.map_or(Bands::of(link.frequency), |n| n.bands)),
                    (_, Some(n)) => (Some(n.signal), n.bands),
                    (_, None) => (None, Bands::default()),
                };
                let tag = fmt::band_tag(bands);
                let mut row = Row::new(&j.name).fan(signal.map_or(0, fmt::signal_level)).subtitle(fmt::joining(l, &j.stage));
                row = row.trail(Trail::Network { locked: locked(j.security) });
                if let Some(tag) = &tag {
                    row = row.tag(tag);
                }
                let joined = widgets::list_toned(&mut c, t, f, y + t.m.card_gap, &[row], &Tone::lit(t));
                out.extend(hits(&joined.rows, &[Action::OpenJoined]));
                out.push(Hit { rect: widgets::round_button(t, joined.rows[0]), action: Action::JoinedDetails });
                y = joined.bottom;
                if let Joining::Connected(link) = &j.stage
                    && let Some(note) = link.reach.as_ref().and_then(|r| fmt::reach(l, r))
                {
                    y = widgets::footnote(&mut c, t, f, y, &note);
                }
            }
            let others: Vec<(usize, &Network)> =
                w.networks.iter().enumerate().filter(|(_, n)| w.joined.as_ref().is_none_or(|j| j.ssid != n.ssid)).collect();
            let (below, rescan) = widgets::section_action(&mut c, t, f, y, l.pick(texts::wlan::NEARBY), l.pick(texts::wlan::REFRESH));
            out.push(Hit { rect: rescan, action: Action::Rescan });
            y = below;
            if others.is_empty() {
                y = widgets::footnote(&mut c, t, f, y - t.m.dp(10.0), l.pick(texts::wlan::LOOKING)) + t.m.card_gap;
            }
            let tags: Vec<Option<String>> = others.iter().map(|(_, n)| fmt::band_tag(n.bands)).collect();
            let mut rows: Vec<Row> = others
                .iter()
                .zip(&tags)
                .map(|((_, n), tag)| {
                    let mut row = Row::new(&n.name).fan(fmt::signal_level(n.signal)).trail(Trail::Network { locked: locked(n.security) });
                    // One joined before is joined again with what is kept
                    // of it.
                    if s.saved.of(n).is_some() {
                        row = row.subtitle(l.pick(texts::wlan::SAVED));
                    }
                    match tag {
                        Some(tag) => row.tag(tag),
                        None => row,
                    }
                })
                .collect();
            // The list ends with adding a network by hand, as the stock one
            // does.
            rows.push(Row::new(l.pick(texts::wlan::ADD_NETWORK)).tint(t.pal.accent).trail(Trail::None));
            let list = widgets::list(&mut c, t, f, y, &rows);
            let mut picks: Vec<Action> = others.iter().map(|(k, _)| Action::JoinNetwork(*k)).collect();
            picks.push(Action::AddNetwork);
            out.extend(hits(&list.rows, &picks));
            // The round buttons come after the rows they sit on, and a touch
            // finds the last control under it.
            for (rect, (k, _)) in list.rows.iter().zip(&others) {
                out.push(Hit { rect: widgets::round_button(t, *rect), action: Action::NetworkDetails(*k) });
            }
            y = list.bottom;
            // The networks kept that no scan finds come last, each to be
            // looked at and forgotten.
            let away: Vec<(usize, &Saved)> = s
                .saved
                .all()
                .iter()
                .enumerate()
                .filter(|(_, k)| w.joined.as_ref().is_none_or(|j| j.ssid != k.ssid) && !w.networks.iter().any(|n| n.ssid == k.ssid && k.fits(n.security)))
                .collect();
            if !away.is_empty() {
                y = widgets::section(&mut c, t, f, y, l.pick(texts::wlan::SAVED_NETWORKS));
                let names: Vec<String> = away.iter().map(|(_, k)| k.name()).collect();
                let rows: Vec<Row> = away
                    .iter()
                    .zip(&names)
                    .map(|((_, k), name)| Row::new(name).fan(0).subtitle(l.pick(texts::wlan::OUT_OF_RANGE)).trail(Trail::Network { locked: locked(k.security) }))
                    .collect();
                let list = widgets::list(&mut c, t, f, y, &rows);
                let picks: Vec<Action> = away.iter().map(|(k, _)| Action::SavedDetails(*k)).collect();
                out.extend(hits(&list.rows, &picks));
                y = list.bottom;
            }
        }
    }
    // How the WLAN behaves at the next start: whether it comes up by itself,
    // and whether a network joined is kept.
    y = widgets::section(&mut c, t, f, y + t.m.card_gap, l.pick(texts::wlan::STARTUP));
    let startup = widgets::list(
        &mut c,
        t,
        f,
        y,
        &[
            Row::new(l.pick(texts::wlan::AUTO_JOIN)).trail(Trail::Switch(s.wlan_auto)),
            Row::new(l.pick(texts::wlan::KEEP_PASSWORD)).trail(Trail::Switch(s.wlan_keep)),
        ],
    );
    out.extend(hits(&startup.rows, &[Action::Toggle(Switch::WlanAuto), Action::Toggle(Switch::WlanKeep)]));
    y = widgets::footnote(&mut c, t, f, startup.bottom, l.pick(texts::wlan::STARTUP_NOTE));
    Frame::new(t, fit(c, t, y), out, l.pick(texts::page::WLAN), top)
}

/// The password of the network chosen: its name, what is typed, a switch
/// to show it, and the keyboard.
pub fn wlan_password(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let network = s.joining.as_ref().expect("the password page is for a network");
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, &network.name);
    let field = widgets::text_field(&mut c, t, f, y, &s.password, !s.show_password);
    out.push(Hit { rect: field.text.rect, action: Action::Caret });
    let show =
        widgets::list(&mut c, t, f, field.bottom + t.m.card_gap, &[Row::new(l.pick(texts::wlan::SHOW_PASSWORD)).trail(Trail::Switch(s.show_password))]);
    out.extend(hits(&show.rows, &[Action::Toggle(Switch::ShowPassword)]));
    keyboard_hits(&mut c, t, f, s, l.pick(texts::wlan::CONNECT), &mut out);
    Frame { caret: Some(field.caret), fields: vec![(Action::Caret, field.text)], ..Frame::new(t, c, out, l.pick(texts::wlan::ENTER_PASSWORD), top) }
}

/// A network added by hand: its name, how it is protected, its password
/// where it takes one with the switch that shows it, and the keyboard,
/// which types into the field touched. The protections open over the page
/// from their row, which alone then answers a touch.
pub fn wlan_add(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let a = s.adding.as_ref().expect("the page adds a network");
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::wlan::NETWORK_NAME));
    let name = widgets::text_field(&mut c, t, f, y, &a.name, false);
    let mut caret = name.caret;
    let mut fields = vec![(Action::TypeInto(Field::Name), name.text)];
    // Held down while its list is open, as the stock row stays.
    let tone = if a.choosing { Tone::page(&t.pressed()) } else { Tone::page(t) };
    let protection = [Row::new(l.pick(texts::wlan::SECURITY_TITLE)).trail(Trail::Choice(fmt::security(l, a.security)))];
    let security = widgets::list_toned(&mut c, t, f, name.bottom + m.card_gap, &protection, &tone);
    out.extend(hits(&security.rows, &[Action::ChooseSecurity]));
    if a.security.password() {
        let y = widgets::section(&mut c, t, f, security.bottom, l.pick(texts::wlan::PASSWORD));
        let password = widgets::text_field(&mut c, t, f, y, &s.password, !s.show_password);
        fields.push((Action::TypeInto(Field::Password), password.text));
        if a.field == Field::Password {
            caret = password.caret;
        }
        let rows = [Row::new(l.pick(texts::wlan::SHOW_PASSWORD)).trail(Trail::Switch(s.show_password))];
        let show = widgets::list(&mut c, t, f, password.bottom + m.card_gap, &rows);
        out.extend(hits(&show.rows, &[Action::Toggle(Switch::ShowPassword)]));
    }
    out.extend(fields.iter().map(|(action, text)| Hit { rect: text.rect, action: *action }));
    keyboard_hits(&mut c, t, f, s, l.pick(texts::wlan::CONNECT), &mut out);
    if !a.choosing {
        return Frame { caret: Some(caret), fields, ..Frame::new(t, c, out, l.pick(texts::wlan::ADD_NETWORK), top) };
    }
    // A touch anywhere off the list closes it.
    out.clear();
    out.push(Hit { rect: Rect::new(0.0, 0.0, m.w as f32, m.h as f32), action: Action::CloseChoices });
    let names = ADDABLE.map(|p| fmt::security(l, p));
    let chosen = ADDABLE.iter().position(|&p| p == a.security);
    let held = ADDABLE.iter().position(|&p| s.held.contains(&Action::PickSecurity(p)));
    let list = widgets::choices(&mut c, t, f, security.rows[0], &names, chosen, held);
    out.extend(hits(&list, &ADDABLE.map(Action::PickSecurity)));
    Frame::new(t, c, out, l.pick(texts::wlan::ADD_NETWORK), top)
}

/// A network's details, in the stock page's grid: for the one chosen, how
/// joining it goes and what it gave, leaving it where it is kept, and
/// forgetting it; for any other, how strong and how protected it is, or
/// that it is out of range, and forgetting it where it is kept.
pub fn wlan_network(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let network = s.details.as_ref().expect("the details page is of a network");
    let w = s.wlan.as_ref().expect("the details page shows on a phone whose WLAN is brought up");
    let joined = w.joined.as_ref().filter(|j| j.ssid == network.ssid);
    let y = widgets::section_first(&mut c, t, f, top, &network.name);
    let detail = |icon, title, value: String| Detail { icon, title, value };
    let security = detail(Outline::Shield, l.pick(texts::wlan::SECURITY_TITLE), fmt::security(l, network.security).to_string());
    let signal = l.pick(texts::wlan::SIGNAL_STRENGTH);
    let title = l.pick(texts::wlan::DETAILS);
    let forget = Row::new(l.pick(texts::wlan::FORGET)).tint(t.pal.danger).trail(Trail::None);
    let Some(j) = joined else {
        let found = w.networks.iter().any(|n| n.ssid == network.ssid && n.security == network.security);
        let items = match found {
            true => vec![
                detail(Outline::Wifi, l.pick(texts::wlan::BANDS), fmt::bands(l, network.bands)),
                detail(Outline::Signal, signal, fmt::signal(l, network.signal).to_string()),
                security,
            ],
            false => vec![detail(Outline::Info, l.pick(texts::wlan::STATUS), l.pick(texts::wlan::OUT_OF_RANGE).to_string()), security],
        };
        let mut y = widgets::detail_grid(&mut c, t, f, y, &items);
        if s.saved.of(network).is_some() {
            let forget = widgets::list(&mut c, t, f, y + t.m.card_gap, &[forget]);
            out.extend(hits(&forget.rows, &[Action::ForgetNetwork]));
            y = forget.bottom;
        }
        return Frame::new(t, fit(c, t, y), out, title, top);
    };
    let mut items = vec![detail(Outline::Info, l.pick(texts::wlan::STATUS), fmt::joining(l, &j.stage).to_string())];
    match &j.stage {
        Joining::Connected(link) => {
            if let Some(n) = link.generation {
                items.push(detail(Outline::Wifi, l.pick(texts::wlan::STANDARD), fmt::generation(l, n)));
            }
            if let Some(speed) = link.speed {
                items.push(detail(Outline::Speed, l.pick(texts::wlan::LINK_SPEED), format!("{speed} Mbps")));
            }
            items.push(detail(Outline::Signal, signal, fmt::signal(l, link.signal).to_string()));
            items.push(security);
            items.push(detail(Outline::Address, l.pick(texts::wlan::IP_ADDRESS), link.address.to_string()));
            items.push(detail(Outline::Mask, l.pick(texts::wlan::SUBNET_MASK), link.mask.to_string()));
            if let Some(router) = link.router {
                items.push(detail(Outline::Router, l.pick(texts::wlan::ROUTER), router.to_string()));
            }
        }
        _ => {
            items.push(detail(Outline::Signal, signal, fmt::signal(l, network.signal).to_string()));
            items.push(security);
        }
    }
    let y = widgets::detail_grid(&mut c, t, f, y, &items);
    // A network kept can be left and stay kept; forgetting it leaves it
    // too.
    let (rows, picks) = match s.saved.get(&network.ssid) {
        Some(_) => (vec![Row::new(l.pick(texts::wlan::DISCONNECT)).tint(t.pal.accent).trail(Trail::None), forget], vec![Action::LeaveNetwork, Action::ForgetNetwork]),
        None => (vec![forget], vec![Action::ForgetNetwork]),
    };
    let leave = widgets::list(&mut c, t, f, y + t.m.card_gap, &rows);
    out.extend(hits(&leave.rows, &picks));
    Frame::new(t, fit(c, t, leave.bottom), out, title, top)
}

/// The file manager, every entry of the folder shown, folders first.
pub fn files(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let (root, none) = (l.pick(texts::files::ROOT), l.pick(texts::files::NONE));
    // Internal storage and a USB drive start their path at their own capsule
    // rather than at the root of the recovery's file tree.
    let (top, skip) = if s.files.path.starts_with("/sdcard") {
        (l.pick(texts::files::STORAGE_DEVICE), 1)
    } else if s.files.path.starts_with("/mnt/usb") {
        (l.pick(texts::place::USB_DRIVE), 2)
    } else {
        (root, 0)
    };
    // With its entries ticked, the folder counts them in its title, its
    // round button ticks them all, and the bar held at the bottom copies,
    // moves or deletes those ticked, faint while none is.
    if let Some(ticked) = &s.ticked {
        let look = |look: DockButton| if ticked.is_empty() { DockButton::Faint } else { look };
        let buttons = [
            (l.pick(texts::files::COPY), look(DockButton::Plain)),
            (l.pick(texts::files::MOVE_TO), look(DockButton::Plain)),
            (l.pick(texts::files::DELETE), look(DockButton::Danger)),
        ];
        let (canvas, rects) = widgets::dock_bar(t, f, files::page(t), None, &buttons);
        let acts = [Action::PickTicked(FileOp::Copy), Action::PickTicked(FileOp::Move), Action::DeleteTicked];
        let title: Cow<'static, str> = match ticked.len() {
            0 => l.pick(texts::files::TICK_ENTRIES).into(),
            n => texts::files::ticked(l, n as u64).into(),
        };
        let all = Some((widgets::Glyph::TickAll, Action::TickAll));
        let dock = Some(Dock { canvas, hits: hits(&rects, &acts) });
        return Frame { dock, button: all, ..listing(cx, &s.files, top, None, none, Action::TickEntry, title, skip) };
    }
    // Entries picked to copy or move go to the folder shown, from the bar
    // held at the bottom, which counts them when they are several.
    let dock = s.clip.as_ref().map(|clip| {
        let go = l.pick(match clip.op {
            FileOp::Copy => texts::files::COPY_HERE,
            FileOp::Move => texts::files::MOVE_HERE,
        });
        let several = (clip.paths.len() > 1).then(|| texts::files::line::items(l, clip.paths.len() as u64));
        let buttons = [(l.pick(texts::common::CANCEL), DockButton::Plain), (go, DockButton::Accent)];
        let (canvas, rects) = widgets::dock_bar(t, f, files::page(t), several.as_deref(), &buttons);
        Dock { canvas, hits: hits(&rects, &[Action::Unpick, Action::Paste]) }
    });
    let button = Some((widgets::Glyph::Terminal, Action::TerminalHere));
    // A folder that was read has more done in it from its second round
    // button, which opens a list under itself.
    let second = s.files.entries.is_ok().then_some((widgets::Glyph::More, Action::OpenFolderMenu));
    let menu = s.folder_menu.then(|| folder_menu(t, f, s));
    let title = if s.files.path.starts_with("/sdcard") {
        l.pick(texts::files::MY_PHONE)
    } else if s.files.path.starts_with("/mnt/usb") {
        l.pick(texts::place::USB_DRIVE)
    } else {
        l.pick(texts::page::FILES)
    };
    let mut frame = Frame { dock, button, second, menu, ..listing(cx, &s.files, top, None, none, Action::OpenEntry, title.into(), skip) };
    // Our own quick tools: a new folder, the sort order, and finding a file.
    frame.tools = vec![
        (widgets::Glyph::FolderPlus, Action::NewFolder),
        (widgets::Glyph::Sliders, Action::Open(Screen::FileSort)),
        (widgets::Glyph::Search, Action::FilesSearch),
    ];
    frame
}

/// A place's folders and the files in them that can be installed, to
/// choose one. A USB drive's page waits for one to be plugged in, and the
/// drive's files show as soon as it is.
pub fn choose(cx: &Ctx, place: Place) -> Frame {
    let (s, l) = (cx.state, cx.state.lang);
    let unreadable;
    let absent = match (place, &s.usb_drive) {
        (Place::UsbDrive, None) => Some((l.pick(texts::choose::NO_USB_DRIVE), l.pick(texts::choose::CONNECT_USB_DRIVE))),
        (Place::UsbDrive, Some(UsbDrive::Unreadable(why))) => {
            unreadable = texts::choose::usb_drive_format(l, why);
            Some((l.pick(texts::usb_drive::UNREADABLE), unreadable.as_str()))
        }
        _ => None,
    };
    let empty = l.pick(texts::choose::NONE);
    listing(cx, s.folder(Screen::Choose(place)), place_name(l, place), absent, empty, Action::ChooseEntry, l.pick(texts::choose::TITLE).into(), 0)
}

/// A place's folders and the `.ko` modules in them, to choose one as
/// KernelSU's module.
pub fn choose_ko(cx: &Ctx, place: Place) -> Frame {
    let (s, l) = (cx.state, cx.state.lang);
    let unreadable;
    let absent = match (place, &s.usb_drive) {
        (Place::UsbDrive, None) => Some((l.pick(texts::choose::NO_USB_DRIVE), l.pick(texts::choose::CONNECT_USB_DRIVE))),
        (Place::UsbDrive, Some(UsbDrive::Unreadable(why))) => {
            unreadable = texts::choose::usb_drive_format(l, why);
            Some((l.pick(texts::usb_drive::UNREADABLE), unreadable.as_str()))
        }
        _ => None,
    };
    let empty = l.pick(texts::choose::NONE);
    listing(
        cx,
        s.folder(Screen::ChooseKo(place)),
        place_name(l, place),
        absent,
        empty,
        Action::ChooseKoEntry,
        l.pick(texts::kernel_su::LOCAL_MODULE).into(),
        0,
    )
}

/// A folder laid out as the stock file manager lays one out: the path as
/// capsules from `top`, held under the bar once scrolled there, then the
/// entries in one list on the plain page, each row drawn as it scrolls into
/// view and touched for `action`. In place of the list, `absent` says why
/// nothing of the folder can be shown, and `empty` that it holds nothing.
#[allow(clippy::too_many_arguments)]
fn listing(
    cx: &Ctx,
    folder: &Folder,
    top: &str,
    absent: Option<(&str, &str)>,
    empty: &str,
    action: fn(usize) -> Action,
    title: Cow<'static, str>,
    skip: usize,
) -> Frame {
    let (t, f) = (cx.t, cx.f);
    let bg = files::page(t);
    let mut c = sheet(cx, t.m.h, bg);
    let rows = match (absent, &folder.entries) {
        (Some((note, why)), _) => {
            files::note(&mut c, t, f, note, Some(why));
            None
        }
        (None, Err(why)) => {
            files::note(&mut c, t, f, cx.state.lang.pick(texts::files::UNREADABLE), Some(why));
            None
        }
        (None, Ok(entries)) if entries.is_empty() => {
            files::note(&mut c, t, f, empty, None);
            None
        }
        (None, Ok(entries)) => Some(files::rows(t, f, entries, action)),
    };
    let pinned = Some(files::strip(t, f, top, &folder.path, skip));
    Frame { bg, rows, pinned, ..Frame::new(t, c, Vec::new(), title, t.m.dp(files::STRIP_TOP_DP)) }
}

/// Row `i` of the page's long list over the whole of `c`, sized for it,
/// drawn as the row comes into view.
pub fn row(screen: Screen, cx: &Ctx, i: usize, c: &mut Canvas) {
    match screen {
        Screen::Files | Screen::Choose(_) | Screen::ChooseKo(_) | Screen::FileSearch => {
            let folder = if screen == Screen::FileSearch { &cx.state.files } else { cx.state.folder(screen) };
            let entries = folder.entries.as_ref().expect("a folder listed draws its rows");
            let ticked = cx.state.ticked.as_ref().filter(|_| screen == Screen::Files).map(|ticked| ticked.contains(&entries[i].name));
            files::row(c, cx.t, cx.f, cx.state.lang, &entries[i], folder.listed, cx.state.zone(), ticked);
        }
        Screen::Installing => widgets::output_row(c, cx.t, cx.f, &cx.state.script_output, i),
        Screen::PartWork => {
            let work = cx.state.part_work.as_ref().expect("the page of partition work shows work");
            widgets::output_row(c, cx.t, cx.f, &work.output, i)
        }
        other => unreachable!("{other:?} draws no list row by row"),
    }
}

/// One entry of a folder, a file or a folder: what it is, and what can be
/// done with it. Deleting asks first, with a swipe.
pub fn file_info(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let e = s.file.as_ref().expect("the file page shows an entry");
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let folder = matches!(e.kind, FileKind::Folder { .. });
    let mut facts = vec![
        (l.pick(texts::files::NAME), e.name.clone()),
        (l.pick(texts::common::LOCATION), Path::new(&s.files.path).join(&e.name).to_string_lossy().into_owned()),
    ];
    let holds = l.pick(texts::files::HOLDS);
    match &e.kind {
        FileKind::Link { target, .. } => facts.push((l.pick(texts::files::POINTS_TO), target.clone())),
        FileKind::Folder { items: Some(n) } => facts.push((holds, texts::files::line::items(l, *n as u64))),
        FileKind::Folder { items: None } => facts.push((holds, l.pick(texts::common::UNREADABLE).to_string())),
        FileKind::File | FileKind::Special => facts.push((l.pick(texts::common::SIZE), texts::files::size(l, e.size, fmt::file_size(e.size)))),
    }
    facts.push((l.pick(texts::files::MODIFIED), fmt::datetime(l, e.modified, s.zone())));
    facts.push((l.pick(texts::files::PERMISSIONS), texts::files::owned_by(l, fmt::mode(e.mode), e.uid, e.gid)));
    let y = widgets::info_card(&mut c, t, f, top, &facts);
    let mut rows = Vec::new();
    let mut acts = Vec::new();
    // Images are flashed; packages and zips that install themselves are
    // installed.
    if installs(e) {
        let image = Path::new(&e.name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("img"));
        rows.push(Row::new(l.pick(if image { texts::files::FLASH } else { texts::page::INSTALL })));
        acts.push(Action::InstallEntry);
    }
    if e.kind == FileKind::File && Path::new(&e.name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("zip")) {
        rows.push(Row::new(l.pick(texts::modules::INSTALL_ZIP)));
        acts.push(Action::InstallAsModule);
    }
    // The list opens the text and code it knows by extension itself; a
    // file it left here may still be text, so the editor is offered for
    // every plain file and turns down what is not UTF-8.
    if e.kind == FileKind::File {
        rows.push(Row::new(l.pick(texts::files::EDIT)));
        acts.push(Action::EditEntry);
    }
    rows.extend([Row::new(l.pick(texts::files::COPY)), Row::new(l.pick(texts::files::MOVE_TO)), Row::new(l.pick(texts::files::RENAME))]);
    acts.extend([Action::PickEntry(FileOp::Copy), Action::PickEntry(FileOp::Move), Action::RenameEntry]);
    // A link's own permissions mean nothing; its target is changed where
    // it is.
    if !matches!(e.kind, FileKind::Link { .. }) {
        rows.push(Row::new(l.pick(texts::files::CHANGE_PERMISSIONS)));
        acts.push(Action::OpenPermissions);
    }
    rows.push(Row::new(l.pick(texts::files::DELETE)).tint(t.pal.danger).trail(Trail::None));
    acts.push(Action::AskDelete);
    let actions = widgets::list(&mut c, t, f, y + t.m.card_gap, &rows);
    let mut out = hits(&actions.rows, &acts);
    let mut bottom = actions.bottom;
    if s.asking_delete {
        let what = match folder {
            true => texts::files::ask_delete_folder(l, &e.name),
            false => texts::files::ask_delete(l, &e.name),
        };
        let y = widgets::footnote(&mut c, t, f, actions.bottom, &what);
        let (label, danger) = confirm_label(Confirm::DeleteEntry, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::DeleteEntry) });
        bottom = track.y + track.h;
    }
    let title = l.pick(if folder { texts::files::FOLDER_INFO } else { texts::files::FILE_INFO });
    Frame::new(t, fit(c, t, bottom), out, title, top)
}

/// The permission bits of the entry the file page shows, a switch each that
/// takes effect at once: reading, writing and running for its owner, its
/// group and everyone else, then the set-ID and sticky bits.
pub fn permissions(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let e = s.file.as_ref().expect("the permissions page shows an entry");
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mode = e.mode & 0o7777;
    let bits = fmt::mode(e.mode);
    use texts::files::mode as said;
    let facts = [(l.pick(texts::files::NAME), e.name.clone()), (l.pick(texts::files::PERMISSIONS), said::bits(l, bits, format!("{mode:04o}")))];
    let mut y = widgets::info_card(&mut c, t, f, top, &facts);
    let mut out = Vec::new();
    let classes = [(said::OWNER, 6), (said::GROUP, 3), (said::OTHERS, 0)];
    let (read, write, run) = (l.pick(said::READ), l.pick(said::WRITE), l.pick(said::EXECUTE));
    let groups = classes.map(|(title, shift)| (l.pick(title), [(read, 4 << shift), (write, 2 << shift), (run, 1 << shift)]));
    let special = (l.pick(said::SPECIAL), [("SUID", 0o4000), ("SGID", 0o2000), (l.pick(said::STICKY), 0o1000)]);
    for (title, bits) in groups.into_iter().chain([special]) {
        y = widgets::section(&mut c, t, f, y, title);
        let rows = bits.map(|(name, bit)| Row::new(name).trail(Trail::Switch(mode & bit != 0)));
        let list = widgets::list(&mut c, t, f, y, &rows);
        out.extend(hits(&list.rows, &bits.map(|(_, bit)| Action::ModeBit(bit))));
        y = list.bottom;
    }
    Frame::new(t, fit(c, t, y), out, l.pick(texts::files::CHANGE_PERMISSIONS), top)
}

/// A new name for the entry the file page shows, typed on the keyboard.
pub fn rename(cx: &Ctx) -> Frame {
    name_page(cx, texts::files::RENAME, texts::files::RENAME_NOTE)
}

fn places(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let mut rows = vec![Row::new(l.pick(texts::place::STORAGE)).trail(Trail::None)];
    if s.usb_drive.is_some() {
        rows.push(Row::new(l.pick(texts::place::USB_DRIVE)).trail(Trail::None));
    }
    rows.push(Row::new(l.pick(texts::files::ROOT)).trail(Trail::None));
    let list = widgets::list(&mut c, t, f, top, &rows);
    let acts: Vec<Action> = (0..rows.len()).map(Action::OpenPlace).collect();
    Frame::new(t, c, hits(&list.rows, &acts), l.pick(texts::files::PLACES), top)
}

/// A page that types an entry's name: the field at its top, `note` under
/// it, and the keyboard.
fn name_page(cx: &Ctx, title: Text, note: Text) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let field = widgets::text_field(&mut c, t, f, top, &s.new_name, false);
    let mut out = vec![Hit { rect: field.text.rect, action: Action::Caret }];
    widgets::footnote(&mut c, t, f, field.bottom, l.pick(note));
    keyboard_hits(&mut c, t, f, s, l.pick(texts::common::DONE), &mut out);
    Frame { caret: Some(field.caret), fields: vec![(Action::Caret, field.text)], ..Frame::new(t, c, out, l.pick(title), top) }
}

/// The name of a folder to make in the folder the file manager shows,
/// typed on the keyboard as an entry's new name is.
pub fn new_folder(cx: &Ctx) -> Frame {
    name_page(cx, texts::files::NEW_FOLDER, texts::files::NEW_FOLDER_NOTE)
}

/// The name of a file to make in the folder the file manager shows and
/// open in the editor, typed on the keyboard as a new folder's is.
pub fn new_file(cx: &Ctx) -> Frame {
    name_page(cx, texts::files::NEW_FILE, texts::files::NEW_FILE_NOTE)
}

/// The list open under the file manager's second round button: what can
/// be done in the folder shown, the choice a finger holds darkened.
pub fn folder_menu(t: &Theme, f: &Fonts, s: &State) -> Menu {
    let l = s.lang;
    let items = s.folder_menu_items();
    let names: Vec<&str> = items
        .iter()
        .map(|item| match item {
            Action::TickEntries => l.pick(texts::files::TICK),
            Action::NewFolder => l.pick(texts::files::NEW_FOLDER),
            Action::NewFile => l.pick(texts::files::NEW_FILE),
            other => unreachable!("{other:?} is not in the folder's list"),
        })
        .collect();
    let held = items.iter().position(|item| s.held.contains(item));
    let (canvas, at, rects) = widgets::button_menu(t, f, 1, &names, held);
    Menu { canvas, at, hits: hits(&rects, &items) }
}

/// The folder entries go to already holds the names of some: which, and
/// what to do with them all.
pub fn clash(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let clash = s.clash.as_ref().expect("the clash page shows a clash");
    let (clip, into, folders) = (&clash.clip, &clash.into, clash.folders);
    use texts::files::clash as said;
    // One name is told in a sentence; several are listed under a sentence
    // of their own. A folder can go into the folder of its name; replacing
    // that one takes all it holds with it, which the choice says.
    let (there, merge, replace, skip, keep_both) = match &clash.taken[..] {
        [name] => {
            let replace = if folders { said::REPLACE_FOLDER_NOTE } else { said::REPLACE_NOTE };
            let skip = match clip.op {
                FileOp::Copy => said::SKIP_COPY,
                FileOp::Move => said::SKIP_MOVE,
            };
            (said::there(l, into, name), said::MERGE_NOTE, replace, skip, said::KEEP_BOTH_NOTE)
        }
        names => {
            let replace = if folders { said::REPLACE_FOLDERS_NOTE_SEVERAL } else { said::REPLACE_NOTE_SEVERAL };
            let skip = match clip.op {
                FileOp::Copy => said::SKIP_COPY_SEVERAL,
                FileOp::Move => said::SKIP_MOVE_SEVERAL,
            };
            let there = format!("{}\n\n{}", said::several(l, into), names.join("\n"));
            (there, said::MERGE_NOTE_SEVERAL, replace, skip, said::KEEP_BOTH_NOTE_SEVERAL)
        }
    };
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let y = widgets::paragraph(&mut c, t, f, top, &there);
    let mut choices = vec![
        (said::REPLACE, replace, ClashChoice::Replace),
        (said::SKIP, skip, ClashChoice::Skip),
        (said::KEEP_BOTH, keep_both, ClashChoice::KeepBoth),
    ];
    if folders {
        choices.insert(0, (said::MERGE, merge, ClashChoice::Merge));
    }
    let rows: Vec<Row> = choices.iter().map(|(title, note, _)| Row::new(l.pick(*title)).subtitle(l.pick(*note))).collect();
    let list = widgets::list(&mut c, t, f, y + t.m.dp(12.0), &rows);
    let out = hits(&list.rows, &choices.iter().map(|(_, _, choice)| Action::Resolve(*choice)).collect::<Vec<_>>());
    Frame::new(t, fit(c, t, list.bottom), out, l.pick(said::TITLE), top)
}

/// The entries ticked in the file manager, about to be deleted: how many
/// and where they are, that they cannot be brought back, and a swipe to
/// delete them.
pub fn delete_entries(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let n = s.ticked.as_ref().expect("the page asks about the entries ticked").len() as u64;
    let mut c = page(cx);
    let top = t.m.content_top;
    let facts = [(l.pick(texts::files::TICKED_ENTRIES), texts::files::line::items(l, n)), (l.pick(texts::common::LOCATION), s.files.path.clone())];
    let y = widgets::info_card(&mut c, t, f, top, &facts);
    let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::files::ASK_DELETE_TICKED));
    let (label, danger) = confirm_label(Confirm::DeleteEntries, s);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    let out = vec![Hit { rect: track, action: Action::Confirm(Confirm::DeleteEntries) }];
    Frame::new(t, c, out, l.pick(texts::files::DELETE), top)
}

/// Copying, moving or deleting: how far it has come and a way to stop it,
/// then, if it did not finish, why.
pub fn file_job(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let job = s.job.as_ref().expect("the job page shows work on files");
    use texts::files::job as said;
    // One entry is named; several are counted.
    let paths = job.task.paths();
    let name = match paths {
        [path] => Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned()),
        several => texts::files::line::items(l, several.len() as u64),
    };
    let share = |(done, total): (u64, u64)| if total == 0 { 0.0 } else { done as f32 / total as f32 };
    // The bar stays while the work measures, so that the button under it
    // does not move. Deleting, and copying entries that hold no bytes, is
    // counted in entries.
    let (detail, done) = match (job.progress, &job.task) {
        (None, _) => (l.pick(texts::installing::GETTING_READY).to_string(), 0.0),
        (Some((bytes, _)), FileTask::Copy { .. }) if bytes.1 > 0 => (said::copied_of(l, fmt::file_size(bytes.0), fmt::file_size(bytes.1)), share(bytes)),
        (Some((bytes, _)), FileTask::Move { .. }) if bytes.1 > 0 => (said::moved_of(l, fmt::file_size(bytes.0), fmt::file_size(bytes.1)), share(bytes)),
        (Some((_, entries)), FileTask::Copy { .. }) => (said::copied_items(l, entries.0, entries.1), share(entries)),
        (Some((_, entries)), FileTask::Move { .. }) => (said::moved_items(l, entries.0, entries.1), share(entries)),
        (Some((_, entries)), FileTask::Delete { .. }) => (said::deleted_items(l, entries.0, entries.1), share(entries)),
    };
    let mut c = page(cx);
    let top = t.m.content_top;
    let y = widgets::progress_card(&mut c, t, f, top, &name, &detail, Some(done));
    let mut out = Vec::new();
    match &job.outcome {
        None => {
            let label = l.pick(if job.stopping { texts::common::STOPPING } else { texts::common::STOP });
            let stop = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopJob]));
            }
        }
        Some(end) => {
            let why = match (end, &job.task) {
                (JobEnd::Stopped, FileTask::Copy { .. }) => l.pick(said::COPY_STOPPED).to_string(),
                (JobEnd::Stopped, FileTask::Move { .. }) => l.pick(said::MOVE_STOPPED).to_string(),
                (JobEnd::Stopped, FileTask::Delete { .. }) => l.pick(said::DELETE_STOPPED).to_string(),
                (JobEnd::Failed(why), FileTask::Copy { .. }) => said::copy_failed(l, why),
                (JobEnd::Failed(why), FileTask::Move { .. }) => said::move_failed(l, why),
                (JobEnd::Failed(why), FileTask::Delete { .. }) => said::delete_failed(l, why),
                (JobEnd::Done, _) => unreachable!("work done leaves its page"),
            };
            // Of several entries, how many the work was through with and
            // how many it left, the one it was on among them.
            let mut y = y;
            if paths.len() > 1 {
                let (did, left) = match &job.task {
                    FileTask::Copy { .. } => (said::COPIED, said::NOT_COPIED),
                    FileTask::Move { .. } => (said::MOVED, said::NOT_MOVED),
                    FileTask::Delete { .. } => (said::DELETED, said::NOT_DELETED),
                };
                let rest = paths.len() as u64 - job.finished;
                let facts = [(l.pick(did), texts::files::line::items(l, job.finished)), (l.pick(left), texts::files::line::items(l, rest))];
                y = widgets::info_card(&mut c, t, f, y + t.m.card_gap, &facts);
            }
            let y = widgets::footnote(&mut c, t, f, y, &why);
            let finish = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(texts::common::DONE)).trail(Trail::None)]);
            out.extend(hits(&finish.rows, &[Action::Back]));
        }
    }
    let title = l.pick(match (&job.task, job.outcome.is_none()) {
        (FileTask::Copy { .. }, true) => said::COPYING,
        (FileTask::Copy { .. }, false) => said::COPY_INCOMPLETE,
        (FileTask::Move { .. }, true) => said::MOVING,
        (FileTask::Move { .. }, false) => said::MOVE_INCOMPLETE,
        (FileTask::Delete { .. }, true) => said::DELETING,
        (FileTask::Delete { .. }, false) => said::DELETE_INCOMPLETE,
    });
    Frame { back: job.outcome.is_some(), ..Frame::new(t, c, out, title, top) }
}

/// A shell on a terminal: the screen it writes, the keys a phone keyboard
/// lacks, and the keyboard, every key of which goes to the shell.
pub fn terminal(cx: &Ctx) -> Frame {
    let (t, f, s) = (cx.t, cx.f, cx.state);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    keyboard_hits(&mut c, t, f, s, s.lang.pick(texts::keyboard::ENTER), &mut out);
    let l = term::layout(t, f, top);
    term::draw(&mut c, t, f, &l, cx.term);
    let held = cx.term.is_some_and(|term| term.ctrl);
    let keys = term::keys(&mut c, t, f, &l, &term::TERM_KEYS, held);
    out.extend(keys.into_iter().map(|(rect, key)| Hit { rect, action: Action::TermKey(key) }));
    Frame { scrollback: Some((l.card, l.pitch)), ..Frame::new(t, c, out, s.lang.pick(texts::page::TERMINAL), top) }
}

/// A text file being read or edited: its name in the bar, where it is and
/// where the cursor stands, and its lines wrapped on a card beside their
/// numbers. A tap on the text brings up the keyboard under the editor's
/// own keys; the bar that finds and replaces, or the one that goes to a
/// line, takes those keys' place. The round button opens a list of what
/// else can be done, and once the text is changed, the one beside it
/// saves it.
pub fn editor(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let ed = s.editor.as_ref().expect("the editor page shows a file");
    let mut c = page(cx);
    let mut out = Vec::new();
    let under = ed.under();
    if under != Under::Nothing {
        let enter = match &ed.bar {
            None => texts::keyboard::NEW_LINE,
            Some(editor::Bar::Find { field: editor::Field::Query, .. }) => texts::editor::NEXT,
            Some(editor::Bar::Find { field: editor::Field::With, .. }) => texts::editor::REPLACE,
            Some(editor::Bar::Goto { .. }) => texts::editor::GO,
        };
        keyboard_hits(&mut c, t, f, s, l.pick(enter), &mut out);
    }
    let lay = editor::layout(t, editor::cell(t, f), under);
    let held: Vec<EditPart> = s.held.iter().filter_map(|action| if let Action::Edit(part) = action { Some(*part) } else { None }).collect();
    let look = editor::Look { lang: l, held: &held, clip: s.text_clip.is_some() };
    let drawn = editor::draw(&mut c, t, f, &lay, ed, &look);
    out.extend(drawn.parts.into_iter().map(|(rect, part)| Hit { rect, action: Action::Edit(part) }));
    // A field of the bar that finds answers as the part that types into
    // it; the one that takes a line's number is the only field there.
    let fields: Vec<(Action, widgets::TextBox)> = drawn
        .fields
        .into_iter()
        .map(|(field, text)| (field.map_or(Action::Caret, |field| Action::Edit(EditPart::Do(EditAct::Into(field)))), text))
        .collect();
    out.extend(fields.iter().filter(|(action, _)| *action == Action::Caret).map(|(action, text)| Hit { rect: text.rect, action: *action }));
    let button = Some((widgets::Glyph::More, Action::Edit(EditPart::Do(EditAct::Menu))));
    let second = ed.changed().then_some((widgets::Glyph::Done, Action::SaveText));
    let menu = ed.menu.then(|| editor_menu(t, f, s));
    let title = editor::name(&ed.path).to_string();
    Frame { header: false, scrollback: Some((lay.card, lay.pitch)), caret: drawn.caret, fields, button, second, menu, ..Frame::new(t, c, out, title, 0.0) }
}

/// The list open under the editor's round button: what else can be done
/// with the text, the choice a finger holds darkened.
pub fn editor_menu(t: &Theme, f: &Fonts, s: &State) -> Menu {
    let l = s.lang;
    let items: Vec<Action> = s.editor_menu_items().into_iter().map(|act| Action::Edit(EditPart::Do(act))).collect();
    let names: Vec<&str> = s
        .editor_menu_items()
        .into_iter()
        .map(|act| match act {
            EditAct::Find => l.pick(texts::editor::FIND_AND_REPLACE),
            EditAct::Goto => l.pick(texts::editor::GO_TO_LINE),
            EditAct::SelectAll => l.pick(texts::editor::SELECT_ALL),
            EditAct::Paste => l.pick(texts::editor::PASTE),
            other => unreachable!("{other:?} is not in the editor's list"),
        })
        .collect();
    let held = items.iter().position(|item| s.held.contains(item));
    let (canvas, at, rects) = widgets::button_menu(t, f, 0, &names, held);
    Menu { canvas, at, hits: hits(&rects, &items) }
}

/// The file the editor shows has changes not saved and is about to be
/// left: which file, and whether to save them first. Going back keeps
/// editing.
pub fn unsaved(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let ed = s.editor.as_ref().expect("the page asks about the file the editor shows");
    let mut c = page(cx);
    let top = t.m.content_top;
    let y = widgets::paragraph(&mut c, t, f, top, &texts::editor::unsaved(l, editor::name(&ed.path)));
    use texts::editor as said;
    let rows = [(said::SAVE, said::SAVE_NOTE), (said::DISCARD, said::DISCARD_NOTE)].map(|(title, note)| Row::new(l.pick(title)).subtitle(l.pick(note)));
    let list = widgets::list(&mut c, t, f, y + t.m.dp(12.0), &rows);
    let out = hits(&list.rows, &[Action::LeaveEditor { save: true }, Action::LeaveEditor { save: false }]);
    Frame::new(t, c, out, l.pick(said::UNSAVED_TITLE), top)
}

/// The languages the pages speak, each named in itself, to speak another.
pub fn language(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let rows: Vec<Row> = Lang::ALL.iter().map(|&k| Row::new(k.name()).trail(Trail::Check(k == l))).collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let out = hits(&list.rows, &Lang::ALL.map(Action::Language));
    Frame::new(t, fit(c, t, list.bottom), out, l.pick(texts::page::LANGUAGE), top)
}

/// The time zone the status bar's clock and the times on the pages keep.
/// On a phone whose installed system's zone is known, a switch follows it
/// and tells which it is; a phone with no system, or one that has set no
/// zone, shows none. Under it a zone is chosen from a part of the world,
/// whose row names the zone kept while that is one of its own.
pub fn time_zone(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = match &s.system_zone {
        Some(zone) => {
            let name = listed(&zone.name).map_or(zone.name.as_str(), |at| l.pick(TIME_ZONES[at].name));
            let system = format!("{} · {name}", fmt::utc_offset(s.now, &zone.rules));
            let follow = Row::new(l.pick(texts::time_zone::FOLLOW_SYSTEM)).subtitle(&system).trail(Trail::Switch(s.follow_system_zone));
            let follow = widgets::list(&mut c, t, f, top, &[follow]);
            out.extend(hits(&follow.rows, &[Action::Toggle(Switch::SystemTimeZone)]));
            widgets::section(&mut c, t, f, follow.bottom, l.pick(texts::time_zone::CHOOSE))
        }
        None => top,
    };
    let kept = s.zone_listed();
    let rows = Region::ALL.map(|region| {
        let row = Row::new(l.pick(region.name()));
        match kept.filter(|&at| TIME_ZONES[at].region == Some(region)) {
            Some(at) => row.trail(Trail::Value(l.pick(TIME_ZONES[at].name))),
            None => row,
        }
    });
    let regions = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&regions.rows, &Region::ALL.map(|region| Action::Open(Screen::TimeZones(region)))));
    let utc = listed(UTC).expect("UTC is a zone listed");
    let offset = fmt::utc_offset(s.now, fmt::rules(utc));
    let universal = Row::new(l.pick(TIME_ZONES[utc].name)).subtitle(&offset).trail(Trail::Check(kept == Some(utc)));
    let universal = widgets::list(&mut c, t, f, regions.bottom + t.m.card_gap, &[universal]);
    out.extend(hits(&universal.rows, &[Action::TimeZone(utc)]));
    let bottom = widgets::footnote(&mut c, t, f, universal.bottom, l.pick(texts::time_zone::NOTE));
    Frame::new(t, fit(c, t, bottom), out, l.pick(texts::page::TIME_ZONE), top)
}

/// The file manager's search page: a field at the top, the folder's matching
/// entries below it, and the keys at the foot.
pub fn file_search(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let query = crate::line::Line::from(s.files_query.clone());
    let field = widgets::search_field(
        &mut c,
        t,
        f,
        m.dp(48.0),
        m.w as f32 - m.dp(96.0),
        m.back_cy,
        &query,
        l.pick(texts::files::SEARCH),
    );
    out.push(Hit {
        rect: field.field,
        action: Action::FilesSearch,
    });
    if let Some(clear) = field.clear {
        out.push(Hit {
            rect: clear,
            action: Action::ClearFilesSearch,
        });
    }
    let rows_top = field.field.y + field.field.h + m.dp(12.0);
    let rows = match &s.files.entries {
        Ok(entries) if !entries.is_empty() => {
            Some(files::rows_at(t, f, entries, Action::OpenEntry, rows_top))
        }
        _ => None,
    };
    let h = widgets::keyboard_height(t) as u32;
    let mut keys = Canvas::new(m.w, h);
    let caps = widgets::keyboard(
        &mut keys,
        t,
        f,
        s.lang,
        0.0,
        s.layer,
        &s.keys_held(),
        l.pick(texts::search::SEARCH),
    );
    let bottom = m.h as f32 - h as f32;
    out.extend(caps.into_iter().map(|(mut rect, cap)| {
        rect.y += bottom;
        Hit {
            rect,
            action: Action::Type(cap),
        }
    }));
    Frame {
        header: false,
        rows,
        keyboard: Some(keys),
        caret: Some(field.caret),
        ..Frame::new(t, c, out, l.pick(texts::files::SEARCH), top)
    }
}

/// The time zones of one part of the world, from the one furthest behind
/// UTC now to the one furthest ahead, each with how far that is and the
/// cities it is known by.
pub fn time_zones(cx: &Ctx, region: Region) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut zones: Vec<usize> = (0..TIME_ZONES.len()).filter(|&at| TIME_ZONES[at].region == Some(region)).collect();
    zones.sort_by_key(|&at| fmt::utc_offset_seconds(s.now, fmt::rules(at)));
    let lines: Vec<String> = zones.iter().map(|&at| format!("{} · {}", fmt::utc_offset(s.now, fmt::rules(at)), l.pick(TIME_ZONES[at].cities))).collect();
    let kept = s.zone_listed();
    let rows: Vec<Row> = zones.iter().zip(&lines).map(|(&at, line)| Row::new(l.pick(TIME_ZONES[at].name)).subtitle(line).trail(Trail::Check(kept == Some(at)))).collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let picks: Vec<Action> = zones.iter().map(|&at| Action::TimeZone(at)).collect();
    Frame::new(t, fit(c, t, list.bottom), hits(&list.rows, &picks), l.pick(region.name()), top)
}

/// Saving the logs, as a bug report asks for them.
pub fn logs(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::logs::CONTENTS));
    let offered = s.logs_offered();
    let mut rows = Vec::new();
    let mut ticks = Vec::new();
    for (k, log) in LOGS.iter().enumerate().filter(|(_, log)| offered.contains(log)) {
        use texts::logs as said;
        let (name, note) = match log {
            Log::Recovery => (said::RECOVERY_LOG, said::RECOVERY_LOG_NOTE),
            Log::Kernel => (said::KERNEL_LOG, said::KERNEL_LOG_NOTE),
            Log::System => (said::SYSTEM_LOG, said::SYSTEM_LOG_NOTE),
            Log::LastStart => (said::LAST_START_LOG, said::LAST_START_LOG_NOTE),
        };
        rows.push(Row::new(l.pick(name)).subtitle(l.pick(note)).trail(Trail::Check(s.logs[k])));
        ticks.push(Action::LogPart(k));
    }
    let parts = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&parts.rows, &ticks));
    let y = widgets::section(&mut c, t, f, parts.bottom, l.pick(texts::logs::SAVE_TO));
    let storage = l.pick(match cx.state.data.storage_open() {
        true => texts::logs::FOLDER,
        false => texts::decrypt::NEEDED,
    });
    let places = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(texts::logs::TEMPORARY)).subtitle(l.pick(texts::logs::TEMPORARY_NOTE)).trail(Trail::Check(s.logs_to == 0)),
        Row::new(place_name(l, Place::Storage)).subtitle(storage).trail(Trail::Check(s.logs_to == 1)),
        Row::new(l.pick(texts::logs::PERSIST)).subtitle(l.pick(texts::logs::PERSIST_NOTE)).trail(Trail::Check(s.logs_to == 2)),
    ]);
    out.extend(hits(&places.rows, &[Action::LogsTo(0), Action::LogsTo(1), Action::LogsTo(2)]));
    let y = widgets::footnote(&mut c, t, f, places.bottom, l.pick(texts::logs::NOTE));
    let export = widgets::button(&mut c, t, f, y + t.m.dp(24.0), l.pick(texts::logs::EXPORT));
    out.push(Hit { rect: export, action: Action::ExportLogs });
    Frame::new(t, fit(c, t, export.y + export.h), out, l.pick(texts::page::LOGS), top)
}

/// The words the licence gives for a program's notice, which every
/// language but English reads its own rendering ahead of.
const LICENSE_ORIGINAL: &str = "Skyward\nCopyright (C) 2026 Kirk Lin\n\n\
This program is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.\n\n\
This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU Affero General Public License for more details.\n\n\
You should have received a copy of the GNU Affero General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.";

/// Skyward's own licence.
pub fn license(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let y = widgets::info_card(&mut c, t, f, top, &[(l.pick(texts::license::TERMS_TITLE), l.pick(texts::license::TERMS).to_string())]);
    let bottom = match l.pick(texts::license::ORIGINAL_ALONE) {
        true => widgets::paragraph(&mut c, t, f, y + t.m.dp(4.0), LICENSE_ORIGINAL),
        false => {
            let y = widgets::paragraph(&mut c, t, f, y + t.m.dp(4.0), l.pick(texts::license::NOTICE));
            let y = widgets::section(&mut c, t, f, y, l.pick(texts::license::ORIGINAL));
            widgets::paragraph(&mut c, t, f, y - t.m.dp(16.0), LICENSE_ORIGINAL)
        }
    };
    Frame::new(t, fit(c, t, bottom), Vec::new(), l.pick(texts::page::LICENSE), top)
}

/// The monospaced typeface's licence, which names the copyright holders on
/// its first lines; the image carries the same file beside the font.
const MONO_LICENSE: &str = include_str!("../../../resources/fonts/KirkMono-OFL.txt");

/// The typefaces, as they name themselves, and the terms each is used under.
pub fn font_license(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let (typeface, version, copyright) = (l.pick(texts::fonts::TYPEFACE), l.pick(texts::fonts::VERSION), l.pick(texts::fonts::COPYRIGHT));
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::fonts::INTERFACE_TEXT));
    let y = widgets::info_card(&mut c, t, f, y, &[
        (typeface, f.info.family.clone()),
        (version, f.info.version.clone()),
        (copyright, f.info.copyright.clone().expect("MiSans names its copyright holder")),
    ]);
    let y = widgets::paragraph(&mut c, t, f, y + t.m.dp(4.0), l.pick(texts::fonts::MISANS));
    let y = widgets::section(&mut c, t, f, y, l.pick(texts::fonts::TERMINAL_TEXT));
    let holders: Vec<&str> = MONO_LICENSE.lines().take_while(|l| l.starts_with("Copyright")).collect();
    let y = widgets::info_card(&mut c, t, f, y, &[
        (typeface, f.mono_info.family.clone()),
        (version, f.mono_info.version.clone()),
        (copyright, holders.join("\n")),
        (l.pick(texts::license::TERMS_TITLE), l.pick(texts::fonts::OFL).to_string()),
    ]);
    let bottom = widgets::paragraph(&mut c, t, f, y + t.m.dp(4.0), l.pick(texts::fonts::MONO));
    Frame::new(t, fit(c, t, bottom), Vec::new(), l.pick(texts::page::FONTS), top)
}

/// Which slot the phone starts from next, as the boot control holds it,
/// and what it holds of each; picking the other and swiping switches.
/// While an update is in flight the slot stays as the update set it.
pub fn slot(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let title = l.pick(texts::slot::BOOT_SLOT);
    let Some(current) = i.slot else {
        widgets::list(&mut c, t, f, top, &[Row::new(l.pick(texts::slot::NO_SLOTS)).trail(Trail::None)]);
        return Frame::new(t, c, out, title, top);
    };
    let slots = match &s.boot_slots {
        Some(Ok(slots)) => *slots,
        Some(Err(why)) => {
            let list = widgets::list(&mut c, t, f, top, &[Row::new(l.pick(texts::slot::UNREADABLE)).trail(Trail::None)]);
            widgets::footnote(&mut c, t, f, list.bottom, why);
            return Frame::new(t, c, out, title, top);
        }
        None => return Frame::new(t, c, out, title, top),
    };
    let chosen = s.next_slot.unwrap_or(slots.active);
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::reboot::NEXT_BOOT));
    let titles = [Slot::A, Slot::B].map(|slot| texts::slot::named(l, slot.letter()));
    let subs = [Slot::A, Slot::B].map(|slot| {
        let k = slot.number() as usize;
        l.pick(match (slot == current, slots.bootable[k], slots.successful[k]) {
            (true, false, _) => texts::slot::RUNNING_UNBOOTABLE,
            (true, true, false) => texts::slot::RUNNING_UNSTARTED,
            (true, true, true) => texts::slot::RUNNING,
            (false, false, _) => texts::slot::OTHER_UNBOOTABLE,
            (false, true, false) => texts::slot::OTHER_UNSTARTED,
            (false, true, true) => texts::slot::OTHER,
        })
    });
    let rows: Vec<Row> =
        [Slot::A, Slot::B].iter().enumerate().map(|(k, &slot)| Row::new(&titles[k]).subtitle(subs[k]).trail(Trail::Check(slot == chosen))).collect();
    let list = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&list.rows, &[Slot::A, Slot::B].map(Action::PickSlot)));
    if let Some(note) = fmt::snapshot_slot_note(l, &i.snapshot) {
        widgets::footnote(&mut c, t, f, list.bottom, note);
        return Frame::new(t, c, out, title, top);
    }
    let y = widgets::footnote(&mut c, t, f, list.bottom, l.pick(texts::slot::SWITCH_NOTE));
    let (label, danger) = confirm_label(Confirm::Slot, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Slot) });
    Frame::new(t, c, out, title, top)
}

/// The two systems as big cards one over the other, laid out as the boot
/// slot page lays out its slots: the main system, in the phone's own
/// partitions, and the second, whose files lie in the data partition, or
/// the place to install one, the one that starts next checked. Picking the
/// other and swiping writes its boot images into the slot that starts
/// next, and restarts into it. Under them, the second system, and removing
/// it.
pub fn systems(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let title = l.pick(texts::page::DUAL_BOOT);
    // While the boot partitions are written, or the second system removed,
    // the page only says so: of a switch the system asked for, perhaps
    // before the systems are read.
    if let Some(work) = s.systems_work {
        let (heading, detail) = match work {
            SystemsWork::Switching(to) => {
                let name = match (&s.systems, to) {
                    (Some(Ok(systems)), Who::Installed) => Some(systems.installed.name.as_str()),
                    (Some(Ok(systems)), Who::Other) => systems.other.as_ref().map(|o| o.name.as_str()),
                    _ => None,
                };
                let heading = match name {
                    Some(name) => texts::systems::switching_to(l, name),
                    None => l.pick(texts::systems::SWITCHING).to_string(),
                };
                (heading, l.pick(texts::systems::WRITING_BOOT_IMAGES))
            }
            SystemsWork::Removing => (l.pick(texts::systems::REMOVING).to_string(), l.pick(texts::systems::GIVING_ROOM_BACK)),
        };
        let y = widgets::progress_card(&mut c, t, f, top, &heading, detail, None);
        let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::systems::KEEP_POWER));
        return Frame::new(t, fit(c, t, y), out, title, top);
    }
    let systems = match &s.systems {
        Some(Ok(systems)) => systems,
        Some(Err(why)) => {
            let list = widgets::list(&mut c, t, f, top, &[Row::new(l.pick(texts::systems::UNREADABLE)).trail(Trail::None)]);
            let y = widgets::footnote(&mut c, t, f, list.bottom, why);
            return Frame::new(t, fit(c, t, y), out, title, top);
        }
        None => return Frame::new(t, fit(c, t, top), out, title, top),
    };
    let starts = starting(systems);
    let chosen = s.system_pick.unwrap_or(starts);
    let second_role = l.pick(texts::systems::SECOND);
    // Boot partitions that hold a second system's image nothing is kept of
    // start neither system the page knows.
    let main = SystemCard {
        role: l.pick(texts::systems::MAIN),
        name: &systems.installed.name,
        detail: systems.installed.version.as_deref().unwrap_or_default(),
        mark: SystemMark::Check(chosen == Who::Installed && systems.held != Held::Unrecorded),
    };
    let second = match &systems.other {
        Some(other) => SystemCard { role: second_role, name: &other.name, detail: &other.version, mark: SystemMark::Check(chosen == Who::Other) },
        None => SystemCard {
            role: second_role,
            name: l.pick(texts::systems::INSTALL),
            detail: l.pick(texts::systems::CHOOSE_PACKAGE),
            mark: SystemMark::Opens,
        },
    };
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::reboot::NEXT_BOOT));
    let shown = widgets::system_cards(&mut c, t, f, y, &[main, second]);
    let second_opens = match systems.other {
        Some(_) => Action::PickSystem(Who::Other),
        None => Action::Open(Screen::Install),
    };
    out.extend(hits(&shown.rows, &[Action::PickSystem(Who::Installed), second_opens]));
    let mut y = shown.bottom + t.m.dp(12.0);
    // Where no second system is installed yet, the page says how much room
    // the data partition has for one, which is the first thing anyone
    // deciding whether to install one wants to know.
    if systems.other.is_none() {
        match systems.free {
            Some(free) => {
                let said = texts::systems::free_room(l, fmt::bytes(free));
                y = widgets::footnote(&mut c, t, f, y, &said);
            }
            // The room is in the data partition, which is only there to count
            // once it is open; until then the page says what comes first.
            None => y = widgets::footnote(&mut c, t, f, y, l.pick(texts::decrypt::NEEDED)),
        }
    }
    if let Some(why) = &s.system_notice {
        y = widgets::info_card(&mut c, t, f, y, &[(l.pick(texts::systems::SECOND_FAILED), why.clone())]);
    }
    if chosen != starts {
        match (chosen, fmt::snapshot_system_note(l, &i.snapshot)) {
            (Who::Other, Some(note)) => y = widgets::footnote(&mut c, t, f, y, note),
            _ => {
                let (label, danger) = confirm_label(Confirm::SwitchSystem, s);
                let track = widgets::confirm(&mut c, t, f, y + t.m.dp(12.0), label, danger, s.confirm);
                out.push(Hit { rect: track, action: Action::Confirm(Confirm::SwitchSystem) });
                y = track.y + track.h;
            }
        }
    }
    y = widgets::footnote(&mut c, t, f, y, l.pick(texts::systems::WHAT));
    match systems.held {
        Held::Recorded => {}
        Held::Rewritten => y = widgets::footnote(&mut c, t, f, y, l.pick(texts::systems::REWRITTEN)),
        Held::Unrecorded => y = widgets::footnote(&mut c, t, f, y, l.pick(texts::systems::UNRECORDED)),
    }
    if systems.other.is_some() && systems.changed {
        y = widgets::footnote(&mut c, t, f, y, l.pick(texts::systems::CHANGED));
    }
    if let Some(other) = &systems.other {
        y = widgets::section(&mut c, t, f, y, second_role);
        let size = fmt::bytes(other.size);
        // The room the data partition has left, beside the room the second
        // system takes, so the page says how much more can be installed.
        let free = systems.free.map(fmt::bytes);
        let mut rows = vec![Row::new(l.pick(texts::systems::SPACE_USED)).trail(Trail::Text(&size))];
        if let Some(free) = &free {
            rows.push(Row::new(l.pick(texts::systems::SPACE_FREE)).trail(Trail::Text(free)));
        }
        let facts = widgets::list(&mut c, t, f, y, &rows);
        let mounted = matches!(s.data, Data::Open | Data::Locked { .. });
        let remove = Row::new(l.pick(texts::systems::REMOVE)).tint(t.pal.danger);
        let (remove, act) = match mounted {
            true => (remove.trail(Trail::None), Action::AskDelete),
            false => (remove.subtitle(l.pick(texts::decrypt::NEEDED)), Action::Open(Screen::Decrypt)),
        };
        let removing = widgets::list(&mut c, t, f, facts.bottom + t.m.card_gap, &[remove]);
        out.extend(hits(&removing.rows, &[act]));
        y = removing.bottom;
        // What is wrong with the second system's places, where anything is:
        // the page says so instead of leaving it for the next switch.
        if let Some(said) = systems.health.said() {
            y = widgets::footnote(&mut c, t, f, y, &said);
        }
        if s.asking_delete && mounted {
            let ask = l.pick(match starts {
                Who::Other => texts::systems::ASK_REMOVE_RUNNING,
                Who::Installed => texts::systems::ASK_REMOVE,
            });
            let y2 = widgets::footnote(&mut c, t, f, y, ask);
            let (label, danger) = confirm_label(Confirm::RemoveSystem, s);
            let track = widgets::confirm(&mut c, t, f, y2 + t.m.dp(24.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(Confirm::RemoveSystem) });
            y = track.y + track.h;
        }
    }
    Frame::new(t, fit(c, t, y), out, title, top)
}

/// The phone's own fastbootd serving the computer: whether it runs, how far
/// the computer has the port, and where to go from here, chosen with the
/// keys and lit where they are.
pub fn fastboot(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let running = l.pick(if s.fastboot.running { texts::fastboot::RUNNING } else { texts::fastboot::NOT_RUNNING });
    let link = l.pick(match s.fastboot.link {
        UsbLink::Connected => texts::fastboot::CONNECTED,
        UsbLink::Connecting => texts::fastboot::CONNECTING,
        UsbLink::Unplugged => texts::fastboot::NO_COMPUTER,
    });
    let slot = i.slot.map(|s| s.letter());
    let mut facts = vec![
        Row::new("fastbootd").trail(Trail::Text(running)),
        Row::new("USB").trail(Trail::Text(link)),
        Row::new(l.pick(texts::specs::CODENAME)).trail(Trail::Text(&i.codename)),
    ];
    if let Some(letter) = slot {
        facts.push(Row::new(l.pick(texts::slot::CURRENT)).trail(Trail::Text(letter)));
    }
    let y = widgets::section_first(&mut c, t, f, top, l.pick(texts::fastboot::STATUS));
    let state = widgets::list(&mut c, t, f, y, &facts);
    let y = widgets::footnote(&mut c, t, f, state.bottom, l.pick(texts::fastboot::NOTE));
    let y = widgets::section(&mut c, t, f, y, l.pick(texts::fastboot::LEAVE));
    let rows: Vec<Row> = FASTBOOT_CHOICES.iter().map(|&(title, _)| Row::new(l.pick(title)).trail(Trail::None)).collect();
    let choices = widgets::list(&mut c, t, f, y, &rows);
    let actions: Vec<Action> = FASTBOOT_CHOICES.iter().map(|&(_, action)| action).collect();
    let out = hits(&choices.rows, &actions);
    widgets::footnote(&mut c, t, f, choices.bottom, l.pick(texts::fastboot::KEYS));
    Frame { back: false, ..Frame::new(t, c, out, "Fastboot", top) }
}

/// Where to go once what the system asked for has stopped or cannot be
/// done, in the order the pages list them.
const AFTERWARDS: [(Text, Action); 3] = [
    (texts::installed::REBOOT_TO_SYSTEM, Action::RebootTo(Target::System)),
    (texts::afterwards::ENTER_RECOVERY, Action::Dismiss),
    (texts::reboot::target::POWER_OFF, Action::RebootTo(Target::PowerOff)),
];

/// The list of [`AFTERWARDS`] at `y`, and where it ends. Work the user
/// chose in the recovery goes back to its home page, rather than into it.
fn afterwards(c: &mut Canvas, t: &Theme, f: &Fonts, l: Lang, y: f32, asked: bool, out: &mut Vec<Hit>) -> f32 {
    let rows: Vec<Row> = AFTERWARDS
        .iter()
        .map(|&(title, action)| Row::new(l.pick(if action == Action::Dismiss && !asked { texts::afterwards::BACK_HOME } else { title })).trail(Trail::None))
        .collect();
    let choices = widgets::list(c, t, f, y, &rows);
    out.extend(hits(&choices.rows, &AFTERWARDS.map(|(_, action)| action)));
    choices.bottom
}

/// Erasing: each part and how far it has come, and once erasing has
/// stopped, why. What the system asked for leaves on its own once it is
/// done, and offers where to go only if it stops; what the user chose
/// offers where to go once it ends either way.
pub fn erase(cx: &Ctx) -> Frame {
    use std::cmp::Ordering;
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let e = &s.erase;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let failed = matches!(e.outcome, Some(Err(_)));
    // Only a part that went wrong was under way; whatever else stopped
    // erasing stopped it before any part began.
    let begun = !failed || matches!(e.outcome, Some(Err(EraseStop::Failed(..))));
    let heading = l.pick(match &e.outcome {
        None => texts::wipe::WIPING,
        Some(Ok(())) => texts::wipe::WIPED,
        Some(Err(_)) => texts::wipe::INCOMPLETE,
    });
    let mut y = widgets::section_first(&mut c, t, f, top, heading);
    if !e.parts.is_empty() {
        let states: Vec<String> = (0..e.parts.len())
            .map(|k| match (k.cmp(&e.done), failed) {
                (Ordering::Less, _) => match e.sizes[k] {
                    Some(bytes @ 1..) => texts::wipe::wiped_size(l, fmt::bytes(bytes)),
                    _ => l.pick(texts::wipe::WIPED).into(),
                },
                (Ordering::Equal, false) => match e.progress {
                    Some((done, total)) if total > 0 => texts::wipe::wiping_share(l, percent(share(done, total))),
                    _ => l.pick(texts::wipe::WIPING).into(),
                },
                (Ordering::Equal, true) if begun => l.pick(texts::common::UNFINISHED).into(),
                (Ordering::Greater, false) => l.pick(texts::common::WAITING).into(),
                (Ordering::Equal | Ordering::Greater, true) => l.pick(texts::wipe::NOT_WIPED).into(),
            })
            .collect();
        // With only the backups kept, what goes of internal storage is the
        // rest of it.
        let name = |part: Part| match (part, e.keep) {
            (Part::Storage, Keep::Backups) => l.pick(texts::wipe::part::STORAGE_REST),
            _ => fmt::part(l, part),
        };
        let rows: Vec<Row> = e.parts.iter().zip(&states).map(|(&part, state)| Row::new(name(part)).trail(Trail::Text(state))).collect();
        y = widgets::list(&mut c, t, f, y, &rows).bottom;
    }
    let keeping = e.reset && e.keep != Keep::Nothing;
    let leaving = l.pick(if s.asked.shutdown_after { texts::parts::leaving::POWER_OFF } else { texts::parts::leaving::REBOOT });
    let notes: Vec<String> = match (&e.outcome, e.asked, e.reset) {
        (Some(Err(stop)), _, _) => {
            let (what, detail) = fmt::erase_stop(l, stop);
            std::iter::once(what).chain(detail).collect()
        }
        (_, true, true) if keeping => vec![l.pick(texts::reset::AFTER_KEEPING).into(), leaving.into()],
        (_, true, true) => {
            let leaving = match s.asked.shutdown_after {
                true => texts::erase::ALL_THEN_POWER_OFF,
                false => texts::erase::ALL_THEN_REBOOT,
            };
            vec![l.pick(leaving).into()]
        }
        (_, true, false) => vec![leaving.into()],
        (None, false, _) => vec![l.pick(texts::wipe::KEEP_POWER).into()],
        (Some(Ok(())), false, true) if keeping => vec![l.pick(texts::reset::AFTER_KEEPING).into()],
        (Some(Ok(())), false, true) => vec![l.pick(texts::erase::MADE_ANEW).into()],
        (Some(Ok(())), false, false) => Vec::new(),
    };
    // A reset that kept files tells what it left, once it is through.
    if let (true, Some(Ok(()))) = (keeping, &e.outcome) {
        let below = widgets::section(&mut c, t, f, y, l.pick(texts::reset::KEPT));
        y = reset_rows(&mut c, t, f, below, &reset_keeps(s, e.keep, e.keep_systems));
    }
    for note in &notes {
        y = widgets::footnote(&mut c, t, f, y, note);
    }
    if let (true, Some(reason)) = (e.asked, &s.asked.reason) {
        y = widgets::info_card(&mut c, t, f, y + t.m.dp(12.0), &[(l.pick(texts::installing::REASON), reason.clone())]);
    }
    if failed || (!e.asked && e.outcome.is_some()) {
        let below = widgets::section(&mut c, t, f, y, l.pick(texts::common::ACTIONS));
        y = afterwards(&mut c, t, f, l, below, e.asked, &mut out);
    }
    let title = l.pick(match (e.reset, e.asked) {
        (true, _) => texts::wipe::RESET,
        (false, true) => texts::erase::WIPE_CACHE,
        (false, false) => texts::page::WIPE,
    });
    Frame { back: false, ..Frame::new(t, fit(c, t, y), out, title, top) }
}

/// The system could not start Android and asks whether to erase all user
/// data: start it again, look around the recovery first, or go on to the
/// factory reset page.
pub fn cant_start(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let mut y = widgets::paragraph(&mut c, t, f, top, l.pick(texts::cant_start::WHAT));
    if let Some(reason) = &s.asked.reason {
        y = widgets::info_card(&mut c, t, f, y + t.m.dp(12.0), &[(l.pick(texts::installing::REASON), reason.clone())]);
    }
    y = widgets::section(&mut c, t, f, y, l.pick(texts::common::ACTIONS));
    let rows = [
        Row::new(l.pick(texts::common::TRY_AGAIN)).subtitle(l.pick(texts::cant_start::STARTS_AGAIN)).trail(Trail::None),
        Row::new(l.pick(texts::afterwards::ENTER_RECOVERY)).subtitle(l.pick(texts::cant_start::WIPES_NOTHING)).trail(Trail::None),
        Row::new(l.pick(texts::wipe::RESET)).subtitle(l.pick(texts::wipe::RESET_SUB)),
    ];
    let choices = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&choices.rows, &[Action::RebootTo(Target::System), Action::Dismiss, Action::Open(Screen::FactoryReset)]));
    Frame { back: false, ..Frame::new(t, c, out, l.pick(texts::cant_start::TITLE), top) }
}

/// Something the system asked of the recovery that it does not do: what
/// was asked, and where to go instead.
pub fn unhandled(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let mut items = vec![(l.pick(texts::unhandled::REQUEST), s.asked.unhandled.clone().unwrap_or_default())];
    if let Some(reason) = &s.asked.reason {
        items.push((l.pick(texts::installing::REASON), reason.clone()));
    }
    let y = widgets::info_card(&mut c, t, f, top, &items);
    let y = widgets::footnote(&mut c, t, f, y, l.pick(texts::unhandled::NOTE));
    let y = widgets::section(&mut c, t, f, y, l.pick(texts::common::ACTIONS));
    afterwards(&mut c, t, f, l, y, true, &mut out);
    Frame { back: false, ..Frame::new(t, c, out, l.pick(texts::unhandled::TITLE), top) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::BackupRefusal;

    fn job(restore: bool, checks: bool) -> BackupJob {
        let plan = vec![("boot".into(), 200), ("system".into(), 800)];
        BackupJob { restore, place: Place::Storage, checks, plan, at: None, outcome: None, stopping: false }
    }

    fn at(item: usize, done: u64, of: u64, checking: bool) -> BackupAt {
        BackupAt { item, done, of, checking }
    }

    #[test]
    fn a_script_shows_its_last_line_until_skyward_goes_back() {
        let said = ["- Flashing boot".to_string(), "  ".to_string()];
        let l = Lang::Hans;
        assert_eq!(script_stage(l, None, &[]), ("正在运行安装脚本", None));
        assert_eq!(script_stage(Lang::En, None, &[]), ("Running the install script", None));
        assert_eq!(script_stage(l, Some(&Stage::Script { thousandths: 250 }), &said), ("- Flashing boot", Some(0.25)), "past a blank line");
        assert_eq!(script_stage(l, Some(&Stage::Reflashing { done: 1, total: 4 }), &said), ("正在重新刷入 Skyward", Some(0.25)));
        assert_eq!(update_stage(Lang::En, Some(&Stage::Reflashing { done: 3, total: 4 })), ("Flashing Skyward again".to_string(), Some(0.75)));
        assert_eq!(update_stage(Lang::Hant, Some(&Stage::Writing { done: 1, total: 4 })).0, "第 1 步，共 3 步：寫入新系統 25%");
    }

    #[test]
    fn a_backup_checks_its_parts_last_and_a_restore_first() {
        // Halfway through writing system, 600 of the 1000 bytes: the first
        // of two passes, then the second.
        assert_eq!(job_progress(&job(false, true), &at(1, 400, 800, false)), (0.3, 600));
        assert_eq!(job_progress(&job(false, true), &at(1, 400, 800, true)), (0.8, 600));
        assert_eq!(job_progress(&job(false, false), &at(1, 400, 800, false)), (0.6, 600), "without a check, writing is all");
        assert_eq!(job_progress(&job(true, true), &at(0, 100, 200, true)), (0.05, 100));
        assert_eq!(job_progress(&job(true, true), &at(0, 100, 200, false)), (0.55, 100));
    }

    #[test]
    fn each_part_says_where_it_stands() {
        let states = |j: &BackupJob| (0..2).map(|k| part_state(Lang::Hans, j, k)).collect::<Vec<_>>();
        let mut b = job(false, true);
        assert_eq!(states(&b), ["等待中", "等待中"]);
        b.at = Some(at(1, 400, 800, false));
        assert_eq!(states(&b), ["已备份", "正在备份 50%"]);
        b.at = Some(at(0, 50, 200, true));
        assert_eq!(states(&b), ["正在校验 25%", "已备份"]);
        b.outcome = Some(BackupEnd::Failed("the backup does not hold what was stored".into()));
        assert_eq!(states(&b), ["未完成", "未校验"]);
        b.outcome = Some(BackupEnd::Saved { name: "20261021-141639".into(), left_out: Vec::new() });
        assert_eq!(states(&b), ["已校验", "已校验"]);
        let mut r = job(true, true);
        r.at = Some(at(1, 0, 800, true));
        assert_eq!(states(&r), ["已校验", "正在校验 0%"]);
        r.at = Some(at(0, 200, 400, false));
        assert_eq!(states(&r), ["正在恢复 50%", "已校验"]);
        r.outcome = Some(BackupEnd::Failed("write /dev/block/by-name/boot_b".into()));
        assert_eq!(states(&r), ["未完成", "未恢复"]);
        r.at = None;
        r.outcome = Some(BackupEnd::Refused(BackupRefusal::OlderAndroid { was: "17".into(), now: "16".into() }));
        assert_eq!(states(&r), ["未开始", "未开始"]);
    }

    #[test]
    fn each_part_says_where_it_stands_in_the_language() {
        let mut b = job(false, true);
        b.at = Some(at(1, 400, 800, false));
        assert_eq!((0..2).map(|k| part_state(Lang::En, &b, k)).collect::<Vec<_>>(), ["Backed up", "Backing up 50%"]);
        let mut r = job(true, true);
        r.at = Some(at(0, 200, 400, false));
        assert_eq!((0..2).map(|k| part_state(Lang::Hant, &r, k)).collect::<Vec<_>>(), ["正在還原 50%", "已驗證"]);
    }
}


/// Draw one layer of a mountain silhouette: trapezoids under each line segment.
fn wallpaper_ridge_layer(c: &mut Canvas, x0: f32, y0: f32, w: f32, h: f32, pts: &[(f32, f32)], base: f32, fill: Rgba, edge: Rgba, thick: f32) {
    for p in pts.windows(2) {
        let (ax, ay) = (x0 + p[0].0 * w, y0 + p[0].1 * h);
        let (bx, by) = (x0 + p[1].0 * w, y0 + p[1].1 * h);
        c.fill_convex(&[(ax, ay), (bx, by), (bx, base), (ax, base)], fill);
        c.line(ax, ay, bx, by, thick, edge);
    }
    if base < y0 + h {
        c.fill_rect(x0, base, w, y0 + h - base, fill);
    }
}

/// The wallpaper behind the home page. Drawn before the home cards; the cards
/// stay opaque, so the pattern is visible around them and in the top margin.
fn paint_wallpaper(c: &mut Canvas, t: &Theme, which: u8) {
    if which == 0 {
        return;
    }
    let w = t.m.w as f32;
    let h = t.m.h as f32;
    let accent = t.pal.accent;
    let thick = t.m.dp(1.0);
    match which {
        1 => {
            c.fill_rect(0.0, 0.0, w, h, Rgba::rgb(0x0b, 0x14, 0x20));
            for i in 0..28u32 {
                let sx = w * (((i * 37) % 97) as f32 + 0.5) / 97.0;
                let sy = t.m.dp(4.0) + t.m.dp(62.0) * (((i * 53) % 89) as f32 / 89.0);
                c.fill_circle(sx, sy, t.m.dp(0.5) + t.m.dp(0.4) * (i % 2) as f32, mix(Rgba::rgb(0x0b, 0x14, 0x20), Rgba::rgb(255, 255, 255), 0.32));
            }
            c.fill_circle(w * 0.80, h * 0.047, t.m.dp(22.0), mix(accent, Rgba::rgb(255, 255, 255), 0.08));
            let far = Rgba::rgb(0x39, 0x50, 0x66);
            let mid = Rgba::rgb(0x22, 0x32, 0x47);
            let near = Rgba::rgb(0x0a, 0x10, 0x17);
            wallpaper_ridge_layer(c, 0.0, 0.0, w, h, &[(0.0, 0.64), (0.10, 0.50), (0.20, 0.60), (0.33, 0.39), (0.43, 0.57), (0.55, 0.48), (0.68, 0.65), (0.79, 0.55), (0.90, 0.64), (1.0, 0.57)], h * 0.64, far, mix(far, accent, 0.42), thick);
            wallpaper_ridge_layer(c, 0.0, 0.0, w, h, &[(0.0, 0.77), (0.15, 0.63), (0.27, 0.73), (0.39, 0.55), (0.51, 0.74), (0.63, 0.62), (0.78, 0.79), (0.92, 0.68), (1.0, 0.74)], h * 0.77, mid, mix(mid, accent, 0.32), thick);
            wallpaper_ridge_layer(c, 0.0, 0.0, w, h, &[(0.0, 0.88), (0.14, 0.77), (0.28, 0.88), (0.42, 0.76), (0.58, 0.92), (0.72, 0.80), (0.87, 0.92), (1.0, 0.82)], h * 0.88, near, mix(near, accent, 0.43), thick);
        }
        2 => {
            c.fill_rect(0.0, 0.0, w, h, Rgba::rgb(0x0b, 0x0d, 0x14));
            let cx = w * 0.70;
            let cy = h * 0.045;
            for (i, k) in [0.17f32, 0.29, 0.42, 0.56, 0.71].iter().enumerate() {
                let r = w * *k;
                c.stroke_circle(cx, cy, r, t.m.dp(1.0), mix(Rgba::rgb(0x2b, 0x30, 0x40), accent, i as f32 * 0.12));
            }
            c.fill_circle(cx - w * 0.42, cy + w * 0.42, t.m.dp(4.0), accent);
            c.fill_circle(cx + w * 0.56, cy + w * 0.56, t.m.dp(4.0), Rgba::rgb(0x6e, 0xa8, 0xff));
            c.fill_circle(cx, cy, t.m.dp(7.0), mix(accent, Rgba::rgb(255, 255, 255), 0.12));
        }
        3 => {
            let bg = Rgba::rgb(0x0b, 0x0b, 0x0d);
            c.fill_rect(0.0, 0.0, w, h, bg);
            let step = t.m.dp(20.0);
            let mut j = 0i32;
            let mut y = step * 0.5;
            while y < h {
                let mut i = 0i32;
                let mut x = step * 0.5;
                while x < w {
                    let t01 = 0.25 + 0.55 * (i as f32 / (w / step)) * (j as f32 / (h / step));
                    let r = t.m.dp(0.8) + t.m.dp(0.6) * t01;
                    let col = if (i * 17 + j * 31) % 43 == 0 { accent } else { mix(bg, Rgba::rgb(0xd1, 0xd7, 0xe0), 0.10 + t01 * 0.16) };
                    c.fill_circle(x, y, r, col);
                    i += 1;
                    x += step;
                }
                j += 1;
                y += step;
            }
        }
        _ => {}
    }
}

/// Small sample of a wallpaper for its choice card, inside the given box.
fn paint_wallpaper_sample(c: &mut Canvas, t: &Theme, x: f32, y: f32, w: f32, h: f32, which: u8) {
    let thick = t.m.dp(0.67);
    match which {
        1 => {
            c.fill_rect(x, y, w, h, Rgba::rgb(0x0b, 0x14, 0x20));
            c.fill_circle(x + w * 0.78, y + h * 0.35, h * 0.15, t.pal.accent);
            wallpaper_ridge_layer(c, x, y, w, h, &[(0.0, 0.62), (0.12, 0.42), (0.25, 0.62), (0.38, 0.34), (0.50, 0.60), (0.65, 0.48), (0.78, 0.68), (0.90, 0.55), (1.0, 0.68)], y + h * 0.75, Rgba::rgb(0x39, 0x50, 0x66), mix(Rgba::rgb(0x39, 0x50, 0x66), t.pal.accent, 0.42), thick);
            wallpaper_ridge_layer(c, x, y, w, h, &[(0.0, 0.82), (0.16, 0.68), (0.30, 0.82), (0.46, 0.64), (0.62, 0.86), (0.78, 0.72), (0.92, 0.86), (1.0, 0.80)], y + h * 0.94, Rgba::rgb(0x1a, 0x28, 0x37), mix(Rgba::rgb(0x1a, 0x28, 0x37), t.pal.accent, 0.36), thick);
        }
        2 => {
            c.fill_rect(x, y, w, h, Rgba::rgb(0x0b, 0x0d, 0x14));
            let cx = x + w * 0.65;
            let cy = y + h * 0.5;
            for (i, k) in [0.17f32, 0.29, 0.42, 0.56].iter().enumerate() {
                c.stroke_circle(cx, cy, h * *k, thick, mix(Rgba::rgb(0x2b, 0x30, 0x40), t.pal.accent, i as f32 * 0.14));
            }
            c.fill_circle(cx + h * 0.29 * 0.86, cy - h * 0.29 * 0.5, h * 0.035, t.pal.accent);
            c.fill_circle(cx, cy, h * 0.04, mix(t.pal.accent, Rgba::rgb(255, 255, 255), 0.12));
        }
        3 => {
            c.fill_rect(x, y, w, h, Rgba::rgb(0x0b, 0x0b, 0x0d));
            let step = (h / 8.0).max(t.m.dp(3.0));
            let mut yy = y + step * 0.5;
            let mut j = 0;
            while yy < y + h {
                let mut xx = x + step * 0.5;
                let mut i = 0;
                while xx < x + w {
                    let col = if (i + j * 3) % 23 == 0 { t.pal.accent } else { mix(Rgba::rgb(0x0b, 0x0b, 0x0d), Rgba::rgb(0xd1, 0xd7, 0xe0), 0.16 + ((i + j) % 5) as f32 * 0.03) };
                    c.fill_circle(xx, yy, (h * 0.008).max(1.1), col);
                    i += 1; xx += step;
                }
                j += 1; yy += step;
            }
        }
        _ => {
            c.fill_rect(x, y, w, h, Rgba::rgb(0, 0, 0));
            c.line(x + w * 0.38, y + h * 0.4, x + w * 0.62, y + h * 0.6, thick * 2.0, Rgba::rgb(0x3a, 0x3d, 0x44));
            c.line(x + w * 0.62, y + h * 0.4, x + w * 0.38, y + h * 0.6, thick * 2.0, Rgba::rgb(0x3a, 0x3d, 0x44));
        }
    }
}

/// The Wallpaper page: four presets, in the same graphite cards as the theme page.
pub fn wallpaper(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let gap = m.dp(12.0);
    let w = (m.w as f32 - m.margin * 2.0 - gap) / 2.0;
    let h = m.dp(146.0);
    let names = [texts::wallpaper::NONE, texts::wallpaper::RIDGE, texts::wallpaper::ORBIT, texts::wallpaper::DOTS];
    for (i, name) in names.iter().enumerate() {
        let x = m.margin + (i % 2) as f32 * (w + gap);
        let y = top + (i / 2) as f32 * (h + gap);
        c.fill_round_rect(x, y, w, h, m.dp(22.0), t.pal.card);
        paint_wallpaper_sample(&mut c, t, x + m.dp(10.0), y + m.dp(10.0), w - m.dp(20.0), h - m.dp(56.0), i as u8);
        c.text_top(&f.heading, l.pick(*name), x + m.dp(16.0), y + h - m.dp(37.0), m.row_title_px, t.pal.text, Some(w - m.dp(32.0)));
        if s.wallpaper == i as u8 {
            c.stroke_round_rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, m.dp(21.0), m.dp(2.0), t.pal.accent);
        }
        out.push(Hit { rect: Rect::new(x, y, w, h), action: Action::Wallpaper(i as u8) });
    }
    let bottom = top + 2.0 * (h + gap) - gap;
    let note = widgets::footnote(&mut c, t, f, bottom + m.dp(6.0), l.pick(texts::wallpaper::NOTE));
    Frame::new(t, c.crop_height(fitted(t, note)), out, l.pick(texts::page::WALLPAPER), top)
}

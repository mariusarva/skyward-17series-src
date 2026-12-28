# Skyward madrid 定制版更新日志

- 日期：2026-12-24
- 适配机型：Xiaomi 18 Pro Max（madrid）
- 系统：OS4.0.37.0.XEOCNXM（Android 17，安全补丁 2026-11-01，内核 6.18.21）
- 镜像：`vendor_boot_skyward_madrid.img`（发布包内；定稿源文件 `work/vendor_boot_skyward_037_rear_gesture_final.img`）
- 镜像 SHA-256：`f8b2a883b4930dfe5e8b8e24cea6dcf84b6f4cbdcde3cb804e4c017c595446e4`
- 基线：Skyward 0.6.1（kirklin/skyward）+ Kinaxie 分支 Root 管理
- 编译人员：酷安众泰集团门卫大爷

> 本文件按时间倒序保存各轮更新与上机记录。顶部为 0.6.1 / OS4.0.37.0.XEOCNXM 定稿；下方较早条目中出现的首页外观、安装页描述、临时镜像名与哈希均为历史中间版本，以顶部条目为准。

## 2026-12-24 0.6.1 更新：v7 首页 / 安装页重做 / 壁纸 / 背屏四卡

> 状态：已在 CN `OS4.0.37.0.XEOCNXM` / B 槽上机验证（ADB root）。最终镜像 `work/vendor_boot_skyward_037_rear_gesture_final.img`，SHA-256 `f8b2a883b4930dfe5e8b8e24cea6dcf84b6f4cbdcde3cb804e4c017c595446e4`；内嵌 `skyward` SHA-256 `ee64e26a530cc957afc61642d90aa3ec93230ea8d80e7b9d3ff8fe9525c5972f`；`system-init` SHA-256 `6dd28ad1c6d5bce85d731d1d3ae07fe2b3e9e062ea56087b12732356394dd2a3`。
>
> **更新说明**：本条目取代下方「新首页 UI + OS4.0.37.0 适配」「新版同步：上游 Skyward 0.6.1」等中间版本的界面描述与临时哈希。下方保留为过程记录；最终外观、镜像哈希、交互以本条目为准。

### 首页 v7（按真机反馈重做）

- 上一版把设备、电量、健康、硬件与系统信息全塞进一张 740px 高的顶部大卡，实机观感过大。v7 改成左右并排两张卡：
  - 左：设备卡（704×380）——Skyward 版本、设备名、系统版本、存储条、槽位 / 已解密 / KernelSU 胶囊
  - 右：电池卡（412×380）——电量环、充电状态、电池健康、循环次数、温度、电压
- 原卡片下半部的硬件 / 系统 / 安全信息收进一条 160px 的轻量摘要条：SoC、RAM、Android、安全补丁、内核、Bootloader 与验证启动状态；点按顶部区域仍进入「关于本机」。
- 恢复 84dp 顶部起点；工具格高度由 72dp 调到 78.67dp（236px），整屏仍铺满 1208×2624。
- 真机截图：`work/screens/home_v7_037_live.png`。

### 安装页 v2 重做

- 顶部「当前系统 + 目标槽位」摘要卡：大号 OS 版本、Android、安全补丁，右侧用 **B → A** 方块和箭头展示当前槽位与目标槽位。
- 安装方式分区：内部存储做成橙色强调主卡；U 盘与电脑（adb sideload）并排两卡。
- 「安装包格式」卡：沿用原有 `WHAT` / `WHAT_WITH_SECOND_SYSTEM` 长文案，按页面宽度自动换行；右侧 `ZIP` / `IMG` / `SPARSE` 标签。
- 「选项」卡：保留验证刷机包签名、安装后合并两枚开关及说明；保留 snapshot 提示与 `recovery_partitions` 条件选项逻辑。
- 新增「安装前建议先备份当前系统」提示卡，点击进入备份页；底部保留版本落款。
- 真机截图：`work/screens/install_v2_live.png`；已验证进入安装页、内部存储进入文件选择页、签名开关切换。
- 新增本地化 key：`install.formats`、`install.target_slot`、`install.backup_hint`、`install.backup_hint_note`（15 个语言文件同步）。

### 壁纸

- 主题页新增「壁纸」入口（位于跟随系统 / 夜间自动深色之前），右侧显示当前壁纸名。
- 内置四款：无 / 山脊 / 轨道 / 点阵；壁纸页 2×2 卡片选择，选中描边。
- `State.wallpaper: u8` 写入 `Settings`（`serde(default)`，读取 `.min(3)`），重启保留；首页绘制前调用 `paint_wallpaper`，卡片仍保持深色。
- 新增本地化 key：`page.wallpaper` 与 `wallpaper.{none,ridge,orbit,dots,note}`。
- 本版只支持内置四款；相册选图、压暗 / 模糊滑杆与大图预览尚未实现。

### 背屏：四张卡 + 自动进度 + 双击切卡

- 状态页从单张时钟扩展为四张卡（时钟 / 电池 / 系统 / 连接），每张普通卡底部有四颗分页点：
  - 电池：电量环、充电状态、健康、循环次数、温度、电压
  - 系统：OS、Android、安全补丁、槽位、数据解密状态、Bootloader、内核
  - 连接：无线传文件地址（开启时）、USB 传输 / ADB / WLAN 开启状态、ADB sideload 等待提示
- 安装、备份或恢复进行时自动显示「进度」页：真实 `Install` / `Stage` / `BackupJob` 状态、步骤文字、百分比、进度条与「请勿断电，等待完成」；任务结束自动回到原卡。
- **背屏触摸适配说明（真机反馈）**：recovery 下这块背屏（`Xiaomi_Touch_Input_1` / event6）只能以双击手势上报 `KEY_WAKEUP`，不会上报 ABS_MT 触点坐标。之前当普通触摸处理，出现了「能双击亮屏但无法切卡」。
  - `input.rs`：把第二块直接触摸设备作为 `which=2` 读入；来自它的 `KEY_WAKEUP` 转为新事件 `Event::RearWake`。
  - `ui.rs`：`RearWake` 既调用 `rear.tap()` 切到下一张卡，也保留 `gesture_wake` 唤醒屏幕。
  - `rear.rs`：每次亮屏 / 启动后通过 `/dev/xiaomi-touch` 选中 touch id 1（ioctl `0x5403`），并以 1032 字节 common-data 结构发送 `Touch_Doubletap_Mode(14)=1`、`Touch_Power_Status(19)=0`，让该屏保持双击手势扫描。
  - 结果：**亮屏 / 熄屏下双击背屏都能切卡**（熄屏双击同时亮屏）；**单击不生效**。
- 背屏数据由 `RearNow { clock, info, state, sideloading }` 提供，以指纹判断是否重绘。
- 真机渲染快照：`work/screens/rear_cards_sheet.png`、`rear_progress.png`。

### 发布包（0.6.1，OS4.0.37.0.XEOCNXM）

- 新发布目录 `out/release/Skyward-0.6.1-madrid-OS4.0.37.0.XEOCNXM/`，同名 ZIP。
- 包内：`vendor_boot_skyward_madrid.img`、`vendor_boot_stock_madrid.img`（0.37 原厂回滚）、`一键刷入.bat` / `flash.ps1`、`一键回滚.bat` / `rollback.ps1`、`使用说明.txt`、`VERSION.txt` / `VERSION.json`、`SHA256SUMS.txt`、自带 `tools/`（adb / fastboot 35）。
- 脚本校验镜像大小与 SHA-256；读取系统版本（接受 `OS4.0.37.0.XEOCNXM`，兼容读回 `OS4.0.37.0.XEOCN`）；确认机型 madrid；自动读取当前活动槽位，刷 `vendor_boot_<槽位>`、`set_active`、`reboot recovery`；需要输入 y 确认（`-Yes` 跳过）。
- 已在系统内用 `flash.ps1 -Yes` 完整实测：读回 `OS4.0.37.0.XEOCNXM` → 进 fastboot → 写入 `vendor_boot_b` OKAY → `set_active b` → 自动回到 Skyward recovery。
- 镜像基底 `work/vendor_boot_037_stock.img`，SHA-256 `c8651a3edc232b4b0b85605792ee70b5a25f72741352e22a7715492c329687e5`；最终 ZIP SHA-256 `fce92deb3cefac61c3a326bcb7d06adbac566424fc9f84c7761f8eb320595a08`。

### 相关开源项目

- 本定制版仓库：<https://github.com/miyangyang/Skyward-madrid>
- 上游 Skyward：<https://github.com/kirklin/skyward>（v0.6.1，AGPL-3.0-or-later）
- 上游 madrid 支持 PR（Lafnaps）：<https://github.com/kirklin/skyward/pull/127>（madrid 适配与槽位保护思路参考）
- Root 管理参考：<https://github.com/Kinaxie/skyward>
- KernelSU：<https://github.com/tiann/KernelSU>
- Magisk：<https://github.com/topjohnwu/Magisk>


## 2026-12-24 新首页 UI + OS4.0.37.0 适配（中间版本；界面与哈希已被顶部 0.6.1 更新取代）

> 状态：已在 CN `OS4.0.37.0.XEOCNXM` / B 槽上机验证。用该版本 OTA 的原厂 `vendor_boot` 重打并刷入 `vendor_boot_b`；ADB root 正常，`/sys/class/drm/card0-DSI-1` 与 `card0-DSI-2` 均 connected / enabled。真机截图确认新首页；点按「设置」进入设置页、返回、点按「安装」进入安装页（显示 OS4.0.37.0.XEOCNXM / 当前槽位 B）均正常。

### 首页结构重做

- 去掉设备卡、三个胶囊、2×2 宫格和「更多」大卡片
- 开放式头部：大号设备名 + 右侧电量圆环（百分比 + 充电状态）
- 全宽存储进度条 + 一行三色状态小点
- 全宽渐变「安装」主操作卡
- 一行三列行动条：备份 / 恢复 / 重启，细线分隔
- 告警保留卡片；工具入口改为无框 hairline 列表（圆形图标、值、chevron）
- 颜色仍用现有主题与强调色（本次实机为极夜 + 橙色强调）
- 相关提交：`ac502e0 feat(ui): redesign the home page as an open dashboard`

### OS4.0.37.0.XEOCNXM 重新适配

- 从 OTA `madrid-ota_full-OS4.0.37.0.XEOCNXM-user-17.0-c3b86cf0fe.zip` 只提取 `vendor_boot.img`；新基底 SHA-256：`c8651a3edc232b4b0b85605792ee70b5a25f72741352e22a7715492c329687e5`
- 新镜像：`work/vendor_boot_skyward_037_ui.img`；SHA-256：`fc9662e0b95666a4f7b2bd02bb4615df6b770920d8b0203fa84b53e30e6acaef`
- 其中 `skyward`：`3f97ed3ad56cc71ba8ae2b55d9db3240eeecf8e74144470ea838c7252192d2d5`；`system-init`：`6dd28ad1c6d5bce85d731d1d3ae07fe2b3e9e062ea56087b12732356394dd2a3`
- 旧 0.36 候选镜像保留作记录，不能用于 0.37
- 真机截图：`work/screens/home_v2_037_live.png`、`after_tap_settings_037.png`、`after_tap_install_037.png`

## 2026-12-24 新版同步：上游 Skyward 0.6.1

> 状态：0.6.1 合并完成；随后重做首页并在 OS4.0.37.0 上重新打包、上机验证（见顶部最新条目）。0.36 的旧候选镜像没有刷过，已作废。基线为 kirklin/skyward v0.6.1（`99785c2`），许可证整体改为 AGPL-3.0-or-later（与上游 0.6.1 一致）。

### 从上游 0.6.1 合并的新功能

- 文本编辑器重做：撤销、选择、查找替换、行号、未保存修改确认、新建文件
- 多点触控键盘、按住连发、文本框光标定位与拖动
- 文件管理：上游新版多选（勾选条目）、新建文件夹 / 新建文件、第二按钮菜单
- 备份：可填写名称和备注，备份详情列出未包含的项目及原因
- 擦除：分配置保留备份或第二系统，选择前显示各部分的容量
- 日志：导出 logcat、pstore 和系统信息；设置新增 ADB 开关
- 更新下载断网后继续下载、亮度曲线与充电、WLAN 记忆网络等改进
- 仓库新增 GitHub issue / PR 模板

### 保留并适配到 0.6.1 的定制

- 首页重做、设备状态卡、2x2 安装 / 备份 / 恢复 / 重启卡片、下拉快捷面板
- 主题与强调色、2x2 主题预览、跟随系统、夜间切换；快捷面板深色 / 手电筒
- KernelSU / Magisk Root 管理（Kinaxie 来源的 `skyward-root`）
- 编译人员 / 编译时间、电池健康、循环次数及温度读数
- 副屏状态显示（`rear.rs`；quiet KMS，已按用户视角左移 44px 避开摄像头）
- A/B 槽位保护：目标槽位 `bootable=false` 时，UI 与运行时 `set_slot` 双重拒绝切换
- 文件搜索、文件排序、Places 等页面定制

### 合并取舍

- 旧版自行实现的多选、内联新建文件夹弹窗、旧编辑器辅助代码、toast 动画、键盘隐藏键被上游新版取代，统一采用上游实现（更完整）
- `devices/madrid.toml` 通过新版 `every_device_configuration_parses` 测试
- 候选镜像：`work/vendor_boot_skyward_036_sync061.img`
- 镜像 SHA-256：`35cf04d8de6c71ad9b14c6013e5ca552d03615c7c80e47683a6253eb357d27d8`
- skyward 二进制 SHA-256：`d252adafbfab0984011d1b003688f9bf8520947d1965c47834a9626a867f319f`
- system-init 二进制 SHA-256：`6dd28ad1c6d5bce85d731d1d3ae07fe2b3e9e062ea56087b12732356394dd2a3`

---

## 2026-12-24 更新：副屏状态显示与槽位安全保护

> 状态：已编译并在 CN `OS4.0.36.0.XEOCNXM` / A 槽上机验证。镜像已刷入 `vendor_boot_a`，Skyward 正常启动，副屏点亮并正常显示 Skyward、时钟、电量；验证时 `/sys/class/drm/card0-DSI-1` 与 `card0-DSI-2` 均为 `enabled`、`connected`、`On`。实测后将内容按用户视角左移 44px，摄像头不再遮挡。槽位拦截逻辑已通过编译，但未实际触发不可启动槽位切换测试。

### 副屏状态显示

- 小米 18 Pro Max 的 DSI-2 后屏（596×976）作为第二块 KMS 面板与前屏同时驱动，前屏 Skyward 页面保持显示
- 后屏绘制横屏状态页（976×596），顺时针旋转 90° 后送显：Skyward 标识、大时钟、电池百分比与进度条
- 状态页水平中心从画布 x=488 调到 532（用户视角左移 44px），让开右侧摄像头，已上机确认不遮挡
- 充电时百分比与进度条变薄荷绿并显示 `+`；电量低于 15% 且未充电时转暖橙色
- 仅分钟、电量或充电状态变化时重绘；前屏熄灭时关闭后屏，重新点亮时恢复显示
- 第二屏使用阻塞式 DRM commit、不请求 page-flip 事件，避免与前屏共用事件队列互相干扰；CRTC 与 primary plane 避开主屏正在使用的
- 第二屏打开失败时只记录日志，不影响正常启动
- 新增 `crates/skyward/src/rear.rs`，`KmsSurface` 增加 `open_secondary()` 与 quiet 副屏模式

### A/B 槽位安全保护

- 槽位页选择“已被标记为无法启动”的槽位并滑动确认时，不再执行 `set_active`，显示提示：槽位 X 已被标记为无法启动，未切换
- 运行时的 `set_slot` 再次检查 bootable 标志（以及 active 是否相同），即使绕过 UI 也不会把启动槽设为不可启动的槽位
- 新增本地化提示 key `toast.slot_unbootable`，15 个语言文件同步补全
- 只拦截 `bootable = false` 的槽位；未要求 `successful = true`，以免阻止切换到刚安装、尚未首次启动的新系统槽位

### 来源与许可

- 副屏与槽位保护的思路参考上游 PR #127（Lafnaps），但代码为本分支按 0.5.2 API 独立实现，未复制其 AGPL 代码；本仓库保持 GPL-3.0-or-later
- 上机镜像：`work/vendor_boot_skyward_036_rear.img`
- 上机镜像 SHA-256：`7f9bf08361687dfa074f3bcd8b4e03cec2b5c6819f29d8a6a2acff88a5faa9e1`
- skyward 二进制 SHA-256：`b8c7040acdc7b88df210167dc8bdcd6217b7ca9f7b865270f05567b1c6d8a635`

---

## 一、新增功能

### 1. 下拉快捷面板
- 从屏幕顶部状态栏区域下拉，面板跟手展开；松手吸附（超过约 35% 展开），否则收回
- 面板下方页面变暗；点面板外、按返回键或在面板上上拉可收起
- 面板内容：
  - 时钟、电量与充电状态
  - 亮度滑条（拖动即时生效）
  - 开关：WLAN（有 WLAN 时显示）、文件传输、无线传输、跟随系统、手电筒、深色
  - 「设置」入口（收起并进入设置）
- 平板分屏（split）模式下不启用

### 2. 文件多选
- 文件管理选择模式下可同时勾选多个条目
- 底部操作条：复制、移动、删除；只勾选一个时额外显示「更多」
- 复制 / 移动：多条目一起进入剪贴板，粘贴时一次处理；同名冲突同样支持多条目
- 删除：进入新页面列出所有被勾选条目，滑动确认后一次性删除
- 底层文件操作、进度页、冲突页均支持多路径

### 3. 主题扩展
- 新增 **8 种可选强调色**：蓝、绿、紫、橙、粉、红、青、金（深浅主题使用不同明度）
- 重新选择主题会恢复该主题自带的强调色
- 新增 **「夜间自动深色」**：按所选时区，07:00–19:00 使用晨雾（浅色），其余时间使用曜石（深色）；与「跟随系统」二选一
- 快捷面板新增 **深色** 开关（月亮图标），手动切换浅色 / 深色，面板保持打开
- 主题页重做为 **2×2 预览卡片**：迷你页面预览（底色、卡片、文字条、开关、强调色），选中项描边

### 4. 手电筒
- 快捷面板一键开关手电筒
- 写入主闪光灯 LED 的亮度节点，开时取最大亮度、关时置 0
- 找不到指定节点时自动扫描 `/sys/class/leds` 中含 `flash` / `torch` 的 LED

### 5. 电池健康与温度
- 「关于」页「电池与存储」卡片新增：
  - 电池健康（健康状态 · 剩余容量百分比）
  - 充电循环次数
  - 电池温度
  - CPU 温度
  - Wi-Fi 温度
- 「全部规格」页补充：电池容量、电池温度、电池健康、充电循环、电压、CPU 温度、Wi-Fi 温度
- 每 1 秒随电池读数一起刷新

### 6. 编译信息
- 「关于」页 Skyward 卡片新增「编译人员」行，显示 **酷安众泰集团门卫大爷**
- 「编译时间」现在会显示实际构建时间（此前在 Windows 下显示 `unknown`）

### 7. Root 管理（自 Kinaxie 分支合并）
- 「高级 → Root」页显示 KernelSU / Magisk 两张卡片及版本、安装状态
- KernelSU：内置 v3.3.1，LKM 模式，`ksud boot-patch`；内置 KMI 覆盖 android12-5.10 至 android17-6.18；可联网获取最新版（失败回退内置）；可选本地 aarch64 内核模块
- Magisk：内置 v31.1，解包 Magisk 的 `magiskboot` / `magiskinit` / `boot_patch.sh` 进行修补
- 写入前自动备份原厂 boot 镜像到内部存储 `Skyward/root/`，可恢复
- 管理器 APK 存到 `Download/Skyward/`
- 模块页可安装 KernelSU / Magisk 模块
- 系统更新后自动给新槽位补 Root（无 / KernelSU / Magisk 可选）

---

## 二、界面与交互改进

### 首页
- 去掉大标题与搜索入口，内容从状态栏下方开始
- 设备状态卡：机型、代号与系统版本、电池电量与充电状态、电池温度、存储占用进度条
- 状态胶囊：槽位、数据分区状态、Root 状态
- 告警行（电量过低、更新待合并、下次启动槽位、双系统异常）
- WLAN、双系统入口
- **四个方块重绘**：安装 / 备份 / 恢复 / 重启改为带彩色图标徽章的卡片（安装为强调色底，备份蓝、恢复绿、重启橙；白色图标；更大的圆角与间距）
- 「更多」列表：挂载、解密、高级、设置、清除数据

### 关于页
- 身份卡片（机型、代号、槽位/解密/锁状态）
- 系统卡片（版本、Android、内核）
- Skyward 卡片（版本、编译人员、编译时间、开源许可）
- 电池与存储卡片（含电池健康、循环、温度、CPU / Wi-Fi 温度）

### 全部规格页
- 12 行基础规格 + 电池健康、循环、温度、电压、CPU / Wi-Fi 温度
- 字体与许可证链接

### 设置
- 无图标列表风格，新增「界面」分组标题
- 主题入口改为预览卡片选择
- 保留亮度、振动、通用、USB、调试等原有设置

### 其他
- 恢复页：带颜色左侧条的卡片列表
- 安装页：选择文件界面支持勾选与底部绿色开始按钮
- 安装进度页：4 个阶段（检查 / 写入 / 校验 / 完成）；安装中显示防断电提示与取消按钮
- 滑动确认条重做：上方说明文字、进度轨道、双箭头、带阴影的圆形滑块
- 清除数据页顶部新增红色危险提示卡

---

## 三、修复

1. **Root 误判**：系统更新后当前槽的 `init_boot` 已回原厂，但 `/data/adb` 的旧 KernelSU / Magisk 残留仍在，导致 Root 页显示「已安装」且安装另一种 Root 被拦截。现改为按当前槽位 `boot` / `init_boot` 的 ramdisk 实际内容判断（解压后检查条目名）；只有镜像读不了时才回退旧逻辑
2. **编译时间显示 unknown**：Windows 下没有 `date` 命令，构建脚本改用 PowerShell 获取时间，并支持环境变量覆盖
3. **选择模式按钮空白**：`tool_glyph` 缺少 `Glyph::Done` 分支，已补上勾号
4. **文件页标题与第 4 个工具按钮重叠**：标题宽度与位置现在会按工具数量避让；标题缓存键加入工具数量
5. **跟随系统深色失效**：按 `settings_system.xml`（ABX 二进制格式）中的 `dark_mode_enable` 读取，失败时回退 `settings_secure.xml` 的 `ui_night_mode`；数据分区打开后自动更新

---

## 四、新增系统节点 / 调用

| 用途 | 节点 / 接口 | 说明 |
|---|---|---|
| 手电筒 | `/sys/class/leds/white:flash-1/brightness`、`max_brightness` | 开 = 最大亮度，关 = 0；备用：扫描 `/sys/class/leds` 中含 flash / torch 的 LED |
| CPU / Wi-Fi 温度 | `/sys/class/thermal/thermal_zone*/type`、`temp` | 每 1 秒读取；CPU 取所有 `cpu*` 热区中最高值，Wi-Fi 取含 `wifi` 的热区 |
| 电池健康 | `/sys/class/power_supply/battery/{cycle_count,charge_full,charge_full_design,temp,voltage_now}` | 数据此前已读取，本版新增界面展示；满充/设计容量计算剩余容量百分比 |
| Root 检测 | 当前槽 `boot` / `init_boot` 分区 → 解压 ramdisk（LZ4 / gzip / 原始 cpio） | KernelSU 特征条目：`kernelsu.ko`、`ksu_config`；Magisk 特征条目：`.backup/.magisk`、`overlay.d/sbin/magisk.xz` |
| 跟随系统主题 | `/data/system/users/0/settings_system.xml`（二进制 ABX）`dark_mode_enable` | 失败回退 `settings_secure.xml` 的 `ui_night_mode`（2=深色，1=浅色） |
| Root 写入 | KernelSU `ksud boot-patch`；Magisk `boot_patch.sh` + `magiskboot` | 写入当前槽的 `boot` 或 `init_boot`，先备份原厂镜像 |
| 屏幕截图（既有） | 电源键 + 音量下键 | 保存到 `/data/media/0/DCIM/Screenshots`；数据分区未打开时暂存 `/skyward/run/screenshots` |

沿用的既有系统能力：FBE 解密（KeyMint / Gatekeeper / Weaver）、WLAN（qca_cld3_fig_v2 + wpa_supplicant）、触摸上报（`touch_report_debug`）、MTP / adb sideload / fastbootd、super 逻辑分区、AVB、文件系统修复与重建、安装脚本环境（7za、zstd、unzip、avbctl、resetprop）。

---

## 五、内部接口 / 结构改动

- `skyward-info`
  - 新增 `Temperatures { cpu, wifi }` 与 `temperatures()`（读 thermal zones）
  - `DeviceInfo` 新增 `temperatures: Temperatures` 字段
- `skyward-ui`
  - 新增 `theme::Accent`（Theme + 8 色，按深浅主题取色）；`App::theme_kind()` 与 `App::theme_of()`，原 `theme()` 改为委托
  - 新增动作：`Action::Torch`、`Action::Accent(Accent)`、`Toggle(Switch::Dark | Switch::NightTheme)`
  - 新增效果：`Effect::Torch(bool)`
  - 新增页面：`Screen::DeleteEntries`；新增确认：`Confirm::DeleteEntries`
  - `State` 新增：`torch`、`accent`、`night_theme`；`Settings` 新增 `accent`、`night_theme`，写入 `/metadata/skyward/settings.json`
  - App 新增：`shade` / `shade_hits`（快捷面板）、`ticked`（多选）、`night_theme`、`accent` 等
  - 多选文件数据模型：`Clip.paths`、`FileTask::{Copy,Move,Delete}` 的 `paths`、`Effect::Paste.paths`、`Effect::Delete(Vec<String>)`
  - 标题缓存键包含工具数量；`tool_glyph` 增加 `Glyph::Done`；新增 `Icon::Torch`、`Icon::Moon`
- `skyward`（运行时）
  - 读数线程的 `Reading::Battery` 现在携带 `Temperatures`
  - `Effect::Torch` 实现写 LED；`paste` / `Effect::Delete` 改为多路径
  - `filework::Task` 的 Copy / Move / Delete 改为 `Vec<PathBuf>`
  - Root 检测新增 `root_in_image()`、`recorded_or_in_data()`，`status()` / `magisk_status()` / `installed_root()` 均改用镜像检测
- `build.rs`
  - 支持 `SKYWARD_BUILD_BY` / `SKYWARD_BUILD_TIME` 覆盖构建信息
  - Windows 下用 PowerShell 取当前时间；新增对应 `rerun-if-env-changed`
- 语言文件：15 种语言同步新增键（强调色、夜间、深色、手电筒、CPU/Wi-Fi 温度、删除所选等）

---

## 六、构建与刷机

- 适配 0.36 原厂 `vendor_boot` 重新打包，注入新的系统程序与 ramdisk；AVB footer 重建
- 一键刷机包：`Skyward-madrid-一键刷机包.zip`
  - 刷机包 SHA-256：`3ba56b431df98253afc33ceab16803cfb061640840166f89210d69ba49f99ea1`
  - 包含 Skyward 镜像、0.36 原厂 `vendor_boot`（回滚用）、0.36 原厂 `init_boot`、一键刷入 / 一键回滚脚本和说明
- 脚本会自动识别当前槽位，支持 `_a` / `_b`
- 刷入只改动 `vendor_boot_<当前槽>` 与活动槽设置；不改 vbmeta / boot / init_boot / userdata

## 七、致谢（开源项目）

- **Skyward** — <https://github.com/kirklin/skyward>：基础 recovery、解密/安装/备份/WLAN/OTA 等全部原有能力
- **Kinaxie/skyward** — <https://github.com/Kinaxie/skyward>：Root 管理（KernelSU / Magisk、模块、自动补 Root）
- **KernelSU** — <https://github.com/tiann/KernelSU>：KernelSU 管理器、`ksud` 与各 KMI 内核模块
- **Magisk** — <https://github.com/topjohnwu/Magisk>：Magisk 管理器、`magiskboot` 与 `magiskinit`
- **Rust 与生态库**：tiny-skia、ab_glyph、ab_glyph_rasterizer、ttf-parser、jiff、svgtypes、png、serde / serde_json、icu_*、zip、lz4_flex、flate2、cpio、evdev、sha2 等
- **字体**：MiSans（小米）、KirkMono
- **Android 工具链**：Android NDK、Rust

---

## 说明与已知限制

- KernelSU 与 Magisk 不能共存，写入另一个前需先恢复原厂 boot
- 系统 OTA 可能覆盖 `init_boot`，Root 会丢失，更新后需重新写入
- 「夜间自动深色」使用固定时段（07:00–19:00 浅色，其余深色），按所选时区计算
- 选择强调色后重新选择主题会恢复该主题自带强调色
- 手电筒使用主闪光灯（`white:flash-1`）的最大亮度；如机型没有该节点会回退扫描其他 flash / torch LED
- 编译信息在构建时写入，不随运行变化

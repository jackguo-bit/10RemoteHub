/**
 * Single source of truth for zero-jargon v1.0 user-facing UI copy (Chinese & English).
 *
 * Rules enforced by unit tests (`src/__tests__/copy.test.ts`):
 * - Zero low-level transport/driver jargon in primary user screens.
 * - Zero hardware vendor or product brand names anywhere.
 */
import { tr } from "./i18n";

export const NAV_TABS = [
  { id: "remotes" as const, get label() { return tr("我的遥控器", "My Remotes"); } },
  { id: "mapping" as const, get label() { return tr("按键映射", "Key Mapping"); } },
  { id: "phone" as const, get label() { return tr("微信扫码遥控", "Phone QR Remote"); } },
  { id: "voice" as const, get label() { return tr("语音设置", "Voice"); } },
  { id: "settings" as const, get label() { return tr("通用设置", "Settings"); } },
] as const;

export type NavTabId = (typeof NAV_TABS)[number]["id"];

export const PAGE_HEADERS: Record<NavTabId, { readonly title: string; readonly subtitle: string }> = {
  remotes: {
    get title() { return tr("我的遥控器", "My Remotes"); },
    get subtitle() {
      return tr(
        "添加、切换和管理遥控器；同类型接收器插上即可自动识别。",
        "Add, switch, and manage remotes; matching receivers are recognized automatically when plugged in."
      );
    },
  },
  mapping: {
    get title() { return tr("按键映射", "Key Mapping"); },
    get subtitle() {
      return tr(
        "点图上的按键或引线设置功能；可按前台应用创建专属覆盖层，未重定义的按键自动继承全局默认。",
        "Click a button or label on the photo to bind actions; create per-app layers while unbound keys inherit defaults."
      );
    },
  },
  phone: {
    get title() { return tr("微信扫码遥控", "Phone QR Remote"); },
    get subtitle() {
      return tr(
        "先用微信扫码打开「飞鼠遥控器」小程序，再在小程序内扫码配对，把手机变成电脑的触控板、体感飞鼠和快捷按键面板。",
        'Scan with WeChat to open the "Squirrel Remote" Mini-Program, then pair inside it to turn your phone into a touchpad, air mouse, and shortcut panel.'
      );
    },
  },
  voice: {
    get title() { return tr("语音设置", "Voice Settings"); },
    get subtitle() {
      return tr(
        "选择麦克风来源，并把你语音软件正在用的快捷键录进来，两边设成一致即可。",
        "Pick your microphone source and record the trigger shortcut used by your speech input app so both match."
      );
    },
  },
  settings: {
    get title() { return tr("通用设置", "General Settings"); },
    get subtitle() {
      return tr(
        "管理本机权限与组件、软件更新、配置备份、登录启动与诊断信息。",
        "Manage language, system permissions & components, updates, backups, launch at login, and diagnostics."
      );
    },
  },
};

export const STATUS_COPY = {
  get keysReady() { return tr("按键已就绪", "Keys ready"); },
  get keysWaiting() { return tr("等待遥控器接入", "Waiting for remote"); },
  get keysNeedReplug() { return tr("请拔下接收器重插一次，再点「重新检测」", "Unplug and replug the receiver, then click Re-detect"); },
  get voiceReady() { return tr("遥控器麦克风已就绪", "Remote mic ready"); },
  get voiceComputerMode() { return tr("使用电脑麦克风", "Using computer mic"); },
  get voiceDisabled() { return tr("语音输入未启用", "Voice input disabled"); },
  get voiceUnavailable() { return tr("遥控器麦克风暂不可用（不影响按键使用）", "Remote mic unavailable (keys still work)"); },
  get exclusiveOn() { return tr("已接管接收器 · 按键不再触发原来的系统功能", "Receiver taken over · keys no longer trigger default OS actions"); },
  get exclusiveOff() { return tr("未接管接收器 · 请在通用设置开启接管", "Receiver not taken over · enable takeover in Settings"); },
  get mappingIdleHint() {
    return tr(
      "单击照片上的按键或引线进行选择 · 双击或 Enter 快速编辑 · 方向键切换按键",
      "Click a button or callout to select · Double-click or press Enter to edit · Arrow keys switch buttons"
    );
  },
};

export const VOICE_SOURCE_OPTIONS = [
  {
    id: "computer" as const,
    get title() { return tr("用电脑麦克风", "Computer Microphone"); },
    get subtitle() {
      return tr(
        "按遥控器语音键呼出输入法，直接对着电脑说话（所有遥控器可用）",
        "Press the remote voice key to trigger dictation and speak into your computer's mic (works with all remotes)"
      );
    },
  },
  {
    id: "remote" as const,
    get title() { return tr("用遥控器麦克风", "Remote Microphone"); },
    get subtitle() {
      return tr(
        "按遥控器语音键对着遥控器说话，声音自动送入语音输入法",
        "Press the remote voice key and speak into the remote; audio routes automatically into your speech input app"
      );
    },
  },
] as const;

export const VOICE_ALIGNMENT_COPY = {
  get step3Title() { return tr("对齐语音软件的快捷键", "Match Your Speech App's Shortcut"); },
  get step3Caption() {
    return tr(
      "你平时在语音输入法里按什么键说话，就把那个键录在下面；如果还没设过，两边随便挑一个不冲突的快捷键设成一样即可。",
      "Record the exact shortcut your dictation / speech input app listens for. If none is set yet, pick any unused shortcut on both sides."
    );
  },
  get shortcutLabel() { return tr("语音软件的唤起键", "Speech App Trigger Shortcut"); },
  get shortcutDesc() {
    return tr(
      "点击右侧按钮后，直接按下你语音软件正在用的快捷键（支持任意单键、修饰键或组合键，无需迁就特定键位）。",
      "Click the button on the right, then press the shortcut your speech app uses (single keys, standalone modifiers, or combos)."
    );
  },
  get modeLabel() { return tr("语音软件的触发方式", "Speech App Trigger Mode"); },
  get modeDesc() {
    return tr(
      "告诉 10RemoteHub 你的语音软件需要怎么按快捷键（不会改动语音软件里的设置；两边按法可独立，例如遥控器按一下切换、电脑后台替你按住快捷键）。",
      "Tell 10RemoteHub how your speech app expects its shortcut to be pressed (this does not change your speech app; both sides are independent — e.g. tap the remote while PC holds the hotkey)."
    );
  },
  get checkHeading() { return tr("去语音软件里核对这两项", "Verify these two settings in your speech app"); },
  get winDoubaoNote() {
    return tr(
      "Windows 提示：虚拟键盘驱动当前未运行，已临时退回系统普通发键（部分语音输入法如豆包右 Alt 或管理员窗口可能无法接收快捷键）；点右侧可一键修复（免重启）。",
      "Windows note: Virtual Keyboard Driver is not running and has fallen back to standard key simulation (some speech apps such as Doubao Right Alt or elevated windows may reject simulated keys); click Repair on the right (no reboot required)."
    );
  },
  get winDoubaoReadyNote() {
    return tr(
      "虚拟键盘驱动已就绪：全部语音输入法（微信、讯飞、豆包右 Alt、系统听写）与管理员权限窗口均按真实硬件键盘统一触发。",
      "Virtual Keyboard Driver active: all speech apps (WeType, iFlytek, Doubao Right Alt, Windows Voice Typing) and elevated windows receive hardware-level keystrokes."
    );
  },
};

export const ONBOARDING_COPY = {
  get macPermIntro() {
    return tr(
      "安装包已内置虚拟麦克风与全部组件。只需在系统设置里开启下面 2 项隐私授权，开启后这里会自动变为已授权。",
      "The installer bundles the virtual microphone and helper components. Just enable the 2 permissions below in System Settings — status updates automatically."
    );
  },
  get macPermTip() {
    return tr(
      "从 1.1.3 或更早版本首次升级到 1.1.4（苹果官方正式签名）后，系统设置里旧的 10RemoteHub 勾选记录会失效（只拨开关不会刷新）；点右侧「已勾选仍未生效？」即可一键清除旧记录并重新勾选。只需重勾这一次，以后升级权限将永久保留。",
      "Upgrading from v1.1.3 or earlier to v1.1.4 (official Apple Developer ID signing)? Old 10RemoteHub entries in System Settings become stale and toggling them will not refresh — click \"Still not working?\" to reset and re-add once. Future upgrades will preserve permissions."
    );
  },
  get winSetupIntro() {
    return tr(
      "Windows 安装包已内置接收器与虚拟麦克风组件（VB-CABLE，安装时自动保留你原有的默认扬声器与麦克风）。下面确认状态即可。",
      "The Windows installer bundles receiver support and VB-CABLE (preserving your existing default speaker and mic). Verify status below."
    );
  },
  get verifyIntro() {
    return tr(
      "现在按一下遥控器上任意一个按键，确认电脑已收到信号（无需先配置动作，也可以直接跳过）。",
      "Press any button on your remote now to confirm signals reach your computer (no bindings needed yet — or skip for now)."
    );
  },
  get voiceOutro() {
    return tr(
      "想用遥控器说话时，只需前往「语音设置」选好麦克风，把你语音输入法正在用的快捷键录进去（两边设成同一个键）即可。",
      "To use voice input, open Voice Settings, pick your mic source, and record the same shortcut your speech app uses."
    );
  },
};

export const ACTION_KIND_LABELS: Record<string, string> = {
  get none() { return tr("未设置", "Unbound"); },
  get shortcut() { return tr("按键 / 组合键", "Key / Shortcut"); },
  get common() { return tr("常见操作", "Common Action"); },
  get hold() { return tr("按住 / 锁定修饰键", "Hold / Latch Modifier"); },
  get toggle_app() { return tr("打开 / 收起应用", "Open / Hide App"); },
  get file() { return tr("打开文件", "Open File"); },
  get minimize_window() { return tr("收起当前窗口", "Minimize Window"); },
  get close_window() { return tr("关闭当前窗口", "Close Window"); },
  get quit_app() { return tr("退出当前应用", "Quit Current App"); },
  get voice() { return tr("语音输入", "Voice Input"); },
  get text() { return tr("输入文本", "Type Text"); },
  get grid() { return tr("九宫格面板", "9-Grid Panel"); },
  get nine_key() { return tr("九键输入", "9-Key Input"); },
  get cheat_sheet() { return tr("键位速查浮层", "Key Cheat Sheet"); },
  get macro() { return tr("多步动作链", "Multi-Step Macro"); },
  get cycle_profile() { return tr("循环切换方案", "Cycle Profile"); },
  get ui_element() { return tr("界面控件动作", "UI Element Action"); },
  get app_menu() { return tr("应用菜单命令", "App Menu Command"); },
  get mouse() { return tr("鼠标按键", "Mouse Button"); },
  get mouse_move() { return tr("鼠标移动模式", "Mouse Move Mode"); },
  get mac_shortcut() { return tr("运行快捷指令", "Run Apple Shortcut"); },
  get repeat_single() { return tr("连发单击动作", "Repeat Tap Action"); },
  get hold_single() { return tr("按住不放", "Hold Key Down"); },
};

export const COMPATIBILITY_COPY = {
  get heading() { return tr("能接入哪些遥控器", "Supported Remotes"); },
  get intro() {
    return tr(
      "不限遥控器外观和按键数量。点「添加遥控器」，选中接入的设备后即可导入遥控器照片并学习按键。",
      "Works regardless of button count or shape. Click Add Remote, pick your device, then import a photo to learn its keys."
    );
  },
  levels: [
    {
      get title() { return tr("直接可用", "Works Out of the Box"); },
      get detail() {
        return tr(
          "常见 USB 接收器与蓝牙遥控器的基础按键，插入或配对即可自动识别。",
          "Standard keys on common USB receivers and Bluetooth remotes work immediately once plugged in or paired."
        );
      },
    },
    {
      get title() { return tr("接管后完整可用", "Full Access After Takeover / Direct Mode"); },
      get detail() {
        return tr(
          "USB 接收器由 App 接管、或蓝牙遥控器经外接蓝牙棒直连后，全部按键和遥控器麦克风都能用，按键也不会再触发原来的系统功能。",
          "With USB receiver takeover or direct external Bluetooth dongle mode, all keys and supported remote mics work without firing default OS actions."
        );
      },
    },
    {
      get title() { return tr("暂不支持的按键", "Currently Unsupported"); },
      get detail() {
        return tr(
          "个别红外专用电源键、手柄式摇杆或私有按键；遇到问题可一键复制脱敏诊断给 AI 排查。",
          "Infrared-only power keys, analog sticks, or unrecognized proprietary buttons; copy redacted diagnostics for AI troubleshooting."
        );
      },
    },
  ] as const,
  get micNote() {
    return tr(
      "麦克风说明：支持语音的配套接收器与直连蓝牙遥控器可直接对着遥控器说话；其他遥控器的语音键同样可一键呼出电脑麦克风语音输入。",
      "Microphone note: Remotes with a recognized voice format stream directly through the remote mic; other remotes can still trigger computer-mic dictation."
    );
  },
};

export const SETTINGS_COPY = {
  get exclusiveTitle() { return tr("接管 USB 接收器", "Take Over USB Receiver"); },
  get exclusiveDesc() {
    return tr(
      "接管后，遥控器按键只触发你设置的动作，不再同时调系统音量或移动光标；需要时可切回「不接管」还原系统驱动。",
      "When enabled, keys only run your configured actions instead of changing system volume or moving the cursor. Switch back anytime to restore the system driver."
    );
  },
  get autostartTitle() { return tr("登录后自动启动", "Launch at Login"); },
  get autostartDesc() {
    return tr(
      "开机后静默驻留后台，关闭窗口不会退出；随手拿起遥控器即可使用。",
      "Starts quietly in the background at login and stays in the tray when closed so your remote is always ready."
    );
  },
  get toggleLosesStart() {
    return tr(
      "谷歌遥控器用「按一下」时，开头约 3 秒收不到声音（短按不出声，松开后约 2 秒才开始收音），建议改用「按住说话」。",
      "On compatible Google Remotes, Tap-to-Toggle loses the first ~3 s of speech due to remote firmware timing. Hold-to-Talk is recommended."
    );
  },
  get autoFocusTitle() { return tr("语音前自动聚焦聊天输入框", "Auto-Focus Chat Input Before Voice"); },
  get autoFocusDesc() {
    return tr(
      "按下语音键时自动把输入光标放回当前聊天软件输入框，避免漏字。",
      "Places the text cursor back into the active chat input box when you press the voice key so words aren't lost."
    );
  },
  get voiceHudTitle() { return tr("语音输入时显示状态浮窗", "Show Voice Status Overlay"); },
  get voiceHudDesc() {
    return tr(
      "按下语音键或正在收音时，在屏幕上显示轻量状态与音量提示；关闭后静默触发语音，不弹出状态条。",
      "Displays a lightweight floating status and level bar while speaking; turn off for silent voice triggering."
    );
  },
  get lowMemTitle() { return tr("关闭窗口时释放界面内存（省内存）", "Release UI Memory When Window Closes"); },
  get lowMemDesc() {
    return tr(
      "关闭主窗口时销毁设置页网页界面，大幅降低常驻内存；收音状态、九键输入、九宫格、鼠标移动等桌面浮窗已改用系统原生轻量窗口，后台状态也能瞬间弹出不卡顿。点托盘/菜单栏图标时自动重新打开设置页。",
      "Destroys the Settings WebView when closed to reduce resident RAM; desktop overlays (voice status, 9-key input, 9-grid, mouse move, and toasts) use lightweight native OS windows so they appear instantly in the background. Clicking the tray/menu-bar icon reopens Settings on demand."
    );
  },
  get appLayersTitle() { return tr("按前台应用自动切换按键层", "Auto-Switch Key Layer by Foreground App"); },
  get appLayersDesc() {
    return tr(
      "切换到已配置专属层的软件时自动生效，未覆盖的按键继续继承全局默认。",
      "Automatically activates per-app overrides when switching apps; unmapped keys inherit the global layer."
    );
  },
  get installHealthTitle() { return tr("系统授权", "System Permissions"); },
  get updateTitle() { return tr("软件更新", "Software Updates"); },
  get updateCaption() {
    return tr(
      "应用内检查新版本并下载官方安装包；升级前会自动备份全部遥控器配置、照片与按键报文。",
      "Check for updates and download official installers in-app; automatically backs up remotes, photos, and bindings before upgrading."
    );
  },
  get updateAutoCheckTitle() { return tr("启动时自动检查新版本", "Check for Updates on Launch"); },
  get updateAutoCheckDesc() {
    return tr(
      "每次打开软件后静默检查一次；仅在发现新版本时轻提示，不会打断当前操作。",
      "Checks silently once at startup and shows a non-intrusive badge only when a newer version is available."
    );
  },
  get updateCheckButton() { return tr("检查更新", "Check for Updates"); },
  get backupTitle() { return tr("配置备份与恢复", "Backup & Restore"); },
  get backupCaption() {
    return tr(
      "完整保存遥控器配置、照片、语音设置与每颗按键的原始报文，升级或重装时可随时一键导入恢复。",
      "Saves all remotes, photos, voice settings, and raw key reports so you can restore in one click after upgrading or reinstalling."
    );
  },
  get backupExportAllButton() { return tr("导出全部备份…", "Export Full Backup…"); },
  get backupImportButton() { return tr("导入配置备份…", "Import Backup…"); },
  get diagnosticsTitle() { return tr("诊断与技术详情", "Diagnostics & Technical Details"); },
  get diagnosticsButton() { return tr("复制诊断信息给 AI", "Copy Diagnostics for AI"); },
  get diagnosticsHint() {
    return tr(
      "只包含脱敏状态与错误码，绝不记录按键内容、录音或个人路径。",
      "Contains only redacted status and error codes — never keystrokes, audio, or personal paths."
    );
  },
};

/** Who drives an external Bluetooth dongle right now (Windows reports it; macOS needs no switch). */
export const DONGLE_MODE_COPY = {
  direct: {
    get pill() { return tr("已直连", "Direct Mode"); },
    get text() { return tr("已切换为直连，可以扫描蓝牙遥控器", "Direct mode active — ready to scan Bluetooth remotes"); },
  },
  system: {
    get pill() { return tr("系统蓝牙在用", "Used by OS Bluetooth"); },
    get text() { return tr("现在由系统蓝牙使用，切换为直连后才能在这里扫描", "Currently controlled by system Bluetooth — switch to direct mode to scan here"); },
  },
  failed: {
    get pill() { return tr("系统用不了", "Unused by OS"); },
    get text() { return tr("系统蓝牙没能用上它，切换为直连就能用", "System Bluetooth couldn't use this dongle — switch to direct mode to enable it"); },
  },
};

export function dongleNeedsSwitch(mode?: string): boolean {
  return mode === "system" || mode === "failed";
}

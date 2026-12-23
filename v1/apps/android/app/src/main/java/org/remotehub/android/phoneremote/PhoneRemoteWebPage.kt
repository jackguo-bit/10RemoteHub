package org.remotehub.android.phoneremote

/**
 * Zero-CDN, mobile-first Chinese web console served directly on [PhoneRemoteServer]'s LAN port.
 * Designed for iPhone / Android / PC browsers to configure Android TVs and phones without installing
 * any companion app:
 * - Tab 1: Physical remote management (create/delete, camera photo upload, live hardware key learning,
 *          click/double/long actions, real installed TV/phone app picker, app-specific layers).
 * - Tab 2: WeChat Mini-Program ("飞鼠遥控器") panel editor strictly filtered to Android / TV actions
 *          (zero PC shortcuts / PPT / desktop window clutter), live-synced via `modes_updated`.
 * - Tab 3: Self-contained backup export/import & curl CLI commands.
 */
internal object PhoneRemoteWebPage {
    fun renderHtml(): String = """<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1" />
<title>10RemoteHub · 局域网配置后台</title>
<style>
  :root {
    --bg: #f4f6fa;
    --card: #ffffff;
    --ink: #0f172a;
    --muted: #64748b;
    --line: #e2e8f0;
    --blue: #0a84ff;
    --blue-soft: #eaf4ff;
    --green: #059669;
    --green-soft: #ecfdf5;
    --amber: #d97706;
    --amber-soft: #fffbeb;
    --red: #dc2626;
    --red-soft: #fef2f2;
  }
  * { box-sizing: border-box; }
  body {
    margin: 0; padding: 16px 12px 60px; background: var(--bg); color: var(--ink);
    font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Microsoft YaHei", sans-serif;
    line-height: 1.5;
  }
  .wrap { max-width: 820px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
  .hero {
    background: linear-gradient(135deg, #0f172a, #1d4ed8);
    color: #fff; border-radius: 18px; padding: 16px 18px;
  }
  .hero h1 { margin: 0 0 4px; font-size: 19px; }
  .hero p { margin: 0; font-size: 12.5px; opacity: 0.9; }
  .card {
    background: var(--card); border: 1px solid var(--line); border-radius: 16px;
    padding: 15px; box-shadow: 0 1px 3px rgba(15,23,42,0.04);
  }
  .card h2 { margin: 0 0 6px; font-size: 16px; }
  .card h3 { margin: 12px 0 6px; font-size: 14px; }
  .hint { margin: 0 0 10px; font-size: 12.5px; color: var(--muted); }
  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
  .col { display: flex; flex-direction: column; gap: 8px; }
  input[type="text"], select, textarea {
    flex: 1; min-width: 140px; padding: 9px 11px; border: 1px solid var(--line);
    border-radius: 10px; font-size: 14px; background: #fff; color: var(--ink);
  }
  input[type="file"] {
    width: 100%; padding: 9px; border: 1px dashed #94a3b8;
    border-radius: 10px; background: #f8fafc; font-size: 13px;
  }
  button {
    border: 0; border-radius: 10px; padding: 9px 14px; font-size: 13.5px;
    font-weight: 600; cursor: pointer; background: var(--blue); color: #fff;
  }
  button.sec { background: #e2e8f0; color: var(--ink); }
  button.green { background: var(--green); color: #fff; }
  button.danger { background: var(--red-soft); color: var(--red); }
  button.ghost { background: var(--blue-soft); color: var(--blue); padding: 7px 11px; font-size: 12.5px; }
  button:disabled { opacity: 0.5; cursor: not-allowed; }
  .tabs {
    display: flex; gap: 6px; background: #e2e8f0; padding: 4px; border-radius: 12px;
  }
  .tab {
    flex: 1; text-align: center; padding: 9px 6px; border-radius: 9px;
    font-size: 13.5px; font-weight: 600; color: var(--muted); cursor: pointer; border: 0; background: transparent;
  }
  .tab.active { background: #fff; color: var(--blue); box-shadow: 0 1px 2px rgba(15,23,42,0.08); }
  .badges { display: flex; gap: 6px; flex-wrap: wrap; margin-top: 8px; }
  .badge {
    display: inline-flex; align-items: center; padding: 2px 9px; border-radius: 999px;
    font-size: 11.5px; font-weight: 600; background: #f1f5f9; color: var(--muted);
  }
  .badge.ok { background: var(--green-soft); color: var(--green); }
  .badge.warn { background: var(--amber-soft); color: var(--amber); }
  .badge.blue { background: var(--blue-soft); color: var(--blue); }
  .msg { display: none; padding: 10px 12px; border-radius: 10px; font-size: 13px; font-weight: 500; }
  .msg.show { display: block; }
  .msg.ok { background: var(--green-soft); color: var(--green); }
  .msg.err { background: var(--red-soft); color: var(--red); }
  .item {
    display: flex; justify-content: space-between; align-items: center; gap: 10px;
    padding: 11px 12px; border: 1px solid var(--line); border-radius: 12px; margin-top: 8px; background: #fff;
  }
  .item.active { border-color: var(--blue); background: #f8fbff; }
  .item-title { font-weight: 600; font-size: 14px; }
  .item-sub { font-size: 12px; color: var(--muted); margin-top: 2px; }
  .remote-canvas {
    position: relative; display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
    align-items: center; gap: 14px; padding: 10px 2px 12px; width: 100%;
  }
  .leader-svg {
    position: absolute; inset: 0; width: 100%; height: 100%;
    pointer-events: none; overflow: visible; z-index: 3;
  }
  .callout-col {
    position: relative; z-index: 4; display: flex; flex-direction: column; gap: 5px;
    min-width: 0;
  }
  .callout-col.left { align-items: stretch; }
  .callout-col.right { align-items: stretch; }
  .callout-card {
    background: #fff; border: 1.5px solid var(--line); border-radius: 9px;
    padding: 5px 8px; cursor: pointer; text-align: left;
    box-shadow: 0 1px 2px rgba(15,23,42,0.04);
    transition: border-color 0.15s, background 0.15s, box-shadow 0.15s;
  }
  .callout-card:hover { border-color: #93c5fd; background: #f8fbff; }
  .callout-card.configured { border-color: #bfdbfe; background: #fafcff; }
  .callout-card.unmapped { padding: 4px 8px; background: #f8fafc; border-style: dashed; }
  .callout-card.active { border-color: var(--blue); border-style: solid; background: var(--blue-soft); box-shadow: 0 0 0 2px rgba(10,132,255,0.2); }
  .callout-title {
    font-size: 12px; font-weight: 700; color: var(--ink); line-height: 1.25;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .callout-sub {
    font-size: 10.5px; color: var(--blue); margin-top: 1px; line-height: 1.3;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .callout-sub.empty { color: var(--muted); }
  .photo-stage {
    position: relative; z-index: 2; display: inline-block; max-width: 100%; border-radius: 18px;
    overflow: visible; border: 2px solid var(--line); background: #0f172a; touch-action: manipulation;
    box-shadow: 0 6px 20px rgba(15,23,42,0.14);
    transition: border-color 0.18s, box-shadow 0.18s;
  }
  .photo-stage.batch-active {
    border-color: var(--green); cursor: crosshair;
    box-shadow: 0 0 0 4px rgba(5,150,105,0.22), 0 6px 18px rgba(15,23,42,0.16);
  }
  .photo-stage img {
    display: block; max-height: 560px; max-width: 215px; width: auto; height: auto;
    border-radius: 16px; user-select: none; -webkit-user-drag: none;
  }
  @media (max-width: 540px) {
    .remote-canvas { gap: 8px; }
    .photo-stage img { max-height: 460px; max-width: 34vw; }
    .callout-card { padding: 4px 6px; border-radius: 8px; }
    .callout-card.unmapped { padding: 3px 6px; }
    .callout-title { font-size: 11px; }
    .callout-sub { font-size: 9.5px; }
  }
  .pin {
    position: absolute; width: 15px; height: 15px; margin-left: -7.5px; margin-top: -7.5px;
    border-radius: 50%; border: 2px solid #fff; background: var(--blue);
    box-shadow: 0 1px 5px rgba(0,0,0,0.45); cursor: pointer; z-index: 5;
    transition: transform 0.14s, background 0.14s;
  }
  .pin.unmapped { background: #64748b; width: 12px; height: 12px; margin-left: -6px; margin-top: -6px; }
  .pin.selected { background: var(--blue); width: 18px; height: 18px; margin-left: -9px; margin-top: -9px; box-shadow: 0 0 0 3px rgba(10,132,255,0.38), 0 2px 6px rgba(0,0,0,0.4); }
  .pin.pending {
    background: #10b981; width: 22px; height: 22px; margin-left: -11px; margin-top: -11px;
    pointer-events: none; z-index: 6; animation: pinPulse 1.1s infinite;
  }
  @keyframes pinPulse {
    0% { box-shadow: 0 0 0 0 rgba(16,185,129,0.65); }
    70% { box-shadow: 0 0 0 11px rgba(16,185,129,0); }
    100% { box-shadow: 0 0 0 0 rgba(16,185,129,0); }
  }
  .canvas-filter-bar {
    display: flex; justify-content: center; gap: 6px; margin-bottom: 6px; flex-wrap: wrap;
  }
  .modal-backdrop {
    position: fixed; inset: 0; background: rgba(15,23,42,0.46); z-index: 60;
    display: flex; align-items: flex-end; justify-content: center; padding: 12px;
    backdrop-filter: blur(3px); -webkit-backdrop-filter: blur(3px);
  }
  @media (min-width: 640px) {
    .modal-backdrop { align-items: center; }
  }
  .modal-backdrop.hidden { display: none; }
  .modal-sheet {
    width: 100%; max-width: 540px; max-height: 88vh; display: flex; flex-direction: column;
    background: #fff; border-radius: 20px; overflow: hidden;
    box-shadow: 0 20px 50px rgba(15,23,42,0.28); border: 1px solid var(--line);
  }
  .modal-head {
    padding: 14px 16px 10px; border-bottom: 1px solid var(--line); flex-shrink: 0;
    display: flex; flex-direction: column; gap: 10px; background: #fff;
  }
  .modal-body {
    padding: 12px 16px 16px; overflow-y: auto; flex: 1; min-height: 0;
    display: flex; flex-direction: column; gap: 12px;
  }
  .modal-foot {
    padding: 10px 16px 14px; border-top: 1px solid var(--line); flex-shrink: 0;
    background: #fff; display: flex; flex-direction: column; gap: 8px;
  }
  .slot-tabs {
    display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px;
    background: #f1f5f9; padding: 4px; border-radius: 12px;
  }
  .slot-tab {
    border: 0; background: transparent; color: var(--muted); font-size: 13.5px; font-weight: 600;
    padding: 8px 6px; border-radius: 9px; cursor: pointer;
    display: flex; align-items: center; justify-content: center; gap: 5px;
  }
  .slot-tab.active { background: #fff; color: var(--ink); box-shadow: 0 1px 3px rgba(15,23,42,0.1); }
  .slot-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--blue); display: inline-block; }
  .act-group {
    background: #f8fafc; border: 1px solid var(--line); border-radius: 13px; padding: 10px 11px;
  }
  .act-group-title {
    font-size: 12px; font-weight: 700; color: var(--muted); margin: 0 0 8px;
    display: flex; align-items: center; justify-content: space-between;
  }
  .act-grid {
    display: flex; flex-wrap: wrap; gap: 6px;
  }
  .act-pill {
    padding: 6px 10px; border-radius: 9px; font-size: 12.5px; font-weight: 600;
    background: #fff; color: var(--ink); border: 1.5px solid var(--line); cursor: pointer;
    transition: border-color 0.12s, background 0.12s, color 0.12s;
  }
  .act-pill:hover { border-color: #93c5fd; background: #f8fbff; }
  .act-pill.selected {
    background: var(--blue-soft); color: var(--blue); border-color: var(--blue);
    box-shadow: 0 0 0 1px rgba(10,132,255,0.16);
  }
  .act-param-card {
    background: var(--blue-soft); border: 1px solid #bfdbfe; border-radius: 12px; padding: 10px 12px;
  }
  .learn-banner {
    padding: 11px 13px; border-radius: 12px; background: var(--blue-soft); border: 1.5px solid #93c5fd;
    color: #1e40af; font-size: 13px; font-weight: 600; line-height: 1.5;
  }
  .learn-banner.step2 {
    background: var(--green-soft); border-color: #34d399; color: #065f46;
  }
  .editor-box {
    margin-top: 10px; padding: 12px; border-radius: 12px; background: #f8fafc; border: 1px solid var(--line);
  }
  .field-label { font-size: 12px; font-weight: 600; color: var(--muted); margin-bottom: 4px; display: block; }
  .chip-row { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 6px; }
  .chip {
    padding: 6px 10px; border-radius: 999px; font-size: 12.5px; font-weight: 600;
    background: #f1f5f9; color: var(--ink); border: 1px solid var(--line); cursor: pointer;
  }
  .chip.active { background: var(--blue-soft); color: var(--blue); border-color: var(--blue); }
  pre {
    margin: 8px 0 0; padding: 10px 12px; border-radius: 10px; background: #0f172a; color: #e2e8f0;
    font-size: 12px; overflow-x: auto; white-space: pre-wrap; word-break: break-all;
  }
  .hidden { display: none; }
</style>
</head>
<body>
<div class="wrap">
  <div class="hero">
    <h1>10RemoteHub 局域网配置后台</h1>
    <p>手机浏览器免装 App 直接配置电视/安卓：拍照、按实体遥控器实时录键、编辑纯净安卓/电视版小程序面板。</p>
  </div>

  <div id="banner" class="msg"></div>

  <div class="card">
    <div class="row">
      <input id="tokenInput" type="text" placeholder="输入设备配对码（扫码打开会自动填入）" autocomplete="off" />
      <button onclick="connectAll()">连接并刷新</button>
    </div>
    <div id="deviceBadges" class="badges hidden"></div>
    <div id="a11yTvHelp" class="editor-box hidden" style="margin-top:10px; background:var(--amber-soft); border-color:#fcd34d;">
      <div class="row" style="justify-content:space-between; align-items:center;">
        <strong style="font-size:14px; color:var(--amber);">无障碍未开启 · 国产电视一键授权</strong>
        <button id="adbAutoBtn" class="green" onclick="enableA11yViaLocalAdb()">⚡ 一键开启电视无障碍（免命令行）</button>
      </div>
      <div class="hint" style="margin:6px 0 6px; color:#92400e;">
        如电视已打开「网络 ADB 调试」，点右上角绿色按钮即可触发电视弹出官方「允许调试吗？」确认框，拿电视遥控器点「允许」就会自动开启无障碍（保留电视自带语音助手，iPhone 也能点）。
      </div>
      <div id="adbAutoStatus" class="hint hidden" style="margin:6px 0; padding:8px 10px; border-radius:8px; background:#fff; color:#0f172a; border:1px solid #fde68a;"></div>
      <details style="margin-top:6px;">
        <summary style="cursor:pointer; font-size:12px; color:#92400e; font-weight:600;">常见品牌电视怎么先打开一次 ADB 调试？（3 步指南）</summary>
        <div class="hint" style="margin-top:6px; color:#78350f; line-height:1.65;">
          • <b>TCL / 雷鸟</b>：电视设置 → 系统 → 关于本机 / 系统信息 → 遥控器依次按「上 下 左 右」（或连续按菜单/确定进入工厂菜单）→ 打开「ADB 调试 / 网络调试」。<br/>
          • <b>海信 / VIDAA</b>：设置 → 关于本机 → 系统信息，遥控器按「菜单」或连续按「确定」进入调试菜单 → 开启 ADB。<br/>
          • <b>创维 / 酷开</b>：系统设置 → 关于本机 → 本机信息，遥控器按「上 上 下 下 左 右 左 右」→ 打开 ADB 调试。<br/>
          • <b>小米 / 红米电视</b>：账号与安全 → 开启「ADB 调试」（小米通常也自带原生无障碍页，可直接去系统设置开启）。<br/>
          • <b>当贝 / 通用安卓盒子</b>：设置 → 关于 → 连续按「版本号」7 次开开发者选项 → 打开「USB / 网络调试」。
        </div>
      </details>
      <details style="margin-top:6px;">
        <summary style="cursor:pointer; font-size:12px; color:#92400e;">备用方式：电脑终端一键安全授权命令（不覆盖原服务）</summary>
        <div class="row" style="justify-content:flex-end; margin-top:6px;">
          <button class="ghost" onclick="copyAdbA11yCmd()">复制命令</button>
        </div>
        <pre id="adbA11yPre" style="margin-top:4px;"></pre>
      </details>
    </div>
  </div>

  <div id="mainArea" class="hidden">
    <div class="tabs">
      <button class="tab active" id="tabBtn-remotes" onclick="switchTab('remotes')">1. 实体遥控器</button>
      <button class="tab" id="tabBtn-panels" onclick="switchTab('panels')">2. 小程序面板</button>
      <button class="tab" id="tabBtn-backup" onclick="switchTab('backup')">3. 备份 / 命令行</button>
    </div>

    <!-- ============ TAB 1: PHYSICAL REMOTES ============ -->
    <div id="tab-remotes" class="col" style="margin-top:12px;">
      <div class="card">
        <div class="row" style="justify-content:space-between;">
          <h2 style="margin:0;">已检测到的遥控器硬件</h2>
          <button class="sec" onclick="refreshDetectedDevices()">刷新扫描</button>
        </div>
        <p class="hint" style="margin-top:4px;">把 2.4G USB 接收器插到电视/手机，或在系统蓝牙里配对遥控器后，这里会自动显示。点一下即可直接建档并开始录键。</p>
        <div id="detectedDeviceList"></div>
      </div>

      <div class="card">
        <div class="row" style="justify-content:space-between;">
          <h2 style="margin:0;">已配置的遥控器</h2>
          <div class="row">
            <button id="autoStartBtn" class="sec" onclick="toggleAutoStart()">开机自启</button>
            <button id="remapBtn" class="sec" onclick="toggleRemapping()">切换改键</button>
          </div>
        </div>
        <p class="hint" style="margin-top:4px;">选一只已添加的遥控器即可上传照片、按实体键录键并设置按键映射。</p>
        <div id="remoteList"></div>
        <details style="margin-top:10px;">
          <summary style="cursor:pointer; font-size:13px; color:var(--muted);">设备暂未插上？也可以手动先建一只配置档案</summary>
          <div class="editor-box" style="margin-top:8px;">
            <div class="field-label">手动新建遥控器档案</div>
            <div class="row">
              <input id="newRemoteName" type="text" placeholder="名称，如：客厅 2.4G 遥控器" />
              <select id="newRemoteTransport" style="max-width:130px;">
                <option value="usb">USB 接收器</option>
                <option value="bluetooth">蓝牙遥控</option>
              </select>
              <button onclick="createRemote()">＋ 新建</button>
            </div>
          </div>
        </details>
      </div>

      <div id="activeRemoteCard" class="card hidden">
        <div class="row" style="justify-content:space-between;">
          <h2 id="activeRemoteTitle" style="margin:0;">当前遥控器</h2>
          <button class="danger" onclick="deleteCurrentRemote()">删除此遥控器</button>
        </div>

        <div id="photoUploadEmptyBox" style="margin-top:10px;">
          <h3>拍照 / 上传遥控器照片（推荐：开启可视化引线与批量点图录键）</h3>
          <p class="hint">用手机拍一张遥控器正面照，或直接选本地图片传给电视；上传后即可在图上连续点按录键并显示左右引线标签。</p>
          <div class="row" style="margin-bottom:10px;">
            <input id="photoFileInput" type="file" accept="image/*" onchange="uploadRemotePhoto(this)" />
          </div>
        </div>

        <div class="row" style="justify-content:space-between; align-items:center; margin-top:10px;">
          <h3 style="margin:0;">按键可视化配置</h3>
          <div class="row">
            <button id="learnBtn" class="green" onclick="toggleKeyLearn()">📷 开启批量点图录键</button>
            <button id="changePhotoBtn" class="sec hidden" onclick="triggerChangePhoto()">更换照片</button>
            <button class="sec" onclick="openManualKeyEditor()">手动新增</button>
          </div>
        </div>

        <div id="learnBanner" class="learn-banner hidden" style="margin-top:8px;">
          第 1 步：请轻点下方遥控器照片上的一颗按键位置，再按手里实体键。
        </div>

        <div id="photoWrap" class="hidden" style="margin-top:10px;">
          <div id="canvasFilterBar" class="canvas-filter-bar hidden"></div>
          <div class="remote-canvas" id="remoteCanvas">
            <svg class="leader-svg" id="leaderSvg"></svg>
            <div class="callout-col left" id="calloutLeft"></div>
            <div class="photo-stage" id="photoStage" onclick="onPhotoTap(event)">
              <img id="remotePhotoImg" alt="遥控器照片" onload="scheduleLeaderLines()" />
              <div id="photoPins"></div>
            </div>
            <div class="callout-col right" id="calloutRight"></div>
          </div>
          <div id="canvasHint" class="hint" style="text-align:center; margin-top:2px;">
            点左右引线标签或图上圆点即可弹窗编辑功能；点上方「📷 开启批量点图录键」可连续点图录多颗键。
          </div>
        </div>

        <div id="bindingEditor" class="modal-backdrop hidden" onclick="onBindingBackdropClick(event)">
          <div class="modal-sheet" onclick="event.stopPropagation()">
            <div class="modal-head">
              <div class="row" style="justify-content:space-between; align-items:flex-start;">
                <div style="flex:1; min-width:0;">
                  <div id="bindEditorHeading" style="font-size:17px; font-weight:700; color:var(--ink);">编辑按键</div>
                  <div id="bindEditorSub" style="font-size:11.5px; color:var(--muted); margin-top:2px;"></div>
                </div>
                <div class="row" style="gap:6px;">
                  <button id="toggleRenameBtn" class="sec" style="padding:6px 10px; font-size:12px;" onclick="toggleRenameInput()">改名</button>
                  <button id="delBindingBtn" class="danger hidden" style="padding:6px 10px; font-size:12px;" onclick="deleteCurrentBinding()">删除</button>
                  <button class="sec" style="padding:6px 10px; font-size:12px;" onclick="closeBindingEditor()">关闭</button>
                </div>
              </div>
              <div id="renameRow" class="row hidden">
                <input id="edKeyName" type="text" placeholder="输入自定义按键名称，如：菜单键" style="width:100%;" oninput="onKeyNameInput(this.value)" />
              </div>
              <div class="slot-tabs" id="slotTabs">
                <button class="slot-tab active" id="slotTabSingle" onclick="switchEditorSlot('Single')">单击</button>
                <button class="slot-tab" id="slotTabDouble" onclick="switchEditorSlot('Double')">双击</button>
                <button class="slot-tab" id="slotTabLong" onclick="switchEditorSlot('Long')">长按</button>
              </div>
            </div>

            <div class="modal-body">
              <div id="activeSlotParamCard" class="act-param-card hidden"></div>
              <div id="groupedActionPicker" class="col" style="gap:10px;"></div>
            </div>

            <div class="modal-foot">
              <div id="editorAssignSummary" style="font-size:12px; color:var(--muted); text-align:center;"></div>
              <button class="green" style="width:100%; padding:11px;" onclick="saveCurrentBinding()">保存此按键</button>
            </div>
          </div>
        </div>

        <div id="bindingList" style="margin-top:10px;"></div>

        <h3>应用专属层（不同 App 自动切换不同按键）</h3>
        <div class="row" style="flex-wrap:wrap; gap:8px;">
          <select id="newLayerAppSelect"></select>
          <select id="newLayerCopyFromSelect" class="hidden" title="可选择复制某个已有应用层的全部定制按键"></select>
          <button class="ghost" onclick="addAppLayer()">＋ 添加应用层</button>
        </div>
        <div id="layerList" style="margin-top:6px;"></div>
      </div>
    </div>

    <!-- ============ TAB 2: MINI-PROGRAM PANEL EDITOR (ANDROID/TV PURE) ============ -->
    <div id="tab-panels" class="col hidden" style="margin-top:12px;">
      <div class="card">
        <h2>「飞鼠遥控器」微信小程序面板配置（安卓 / 电视专用）</h2>
        <p class="hint">
          只保留安卓手机和电视真正能用的动作（已自动隐藏电脑组合键、PPT 放映、Mac 快捷指令等干扰项）。保存后会直接存入本机并实时同步给已连上的微信小程序。
        </p>
        <div class="row">
          <button onclick="createPanelFromTemplate('tv')">＋ 新建「电视 / 刷屏遥控」面板</button>
          <button class="sec" onclick="createPanelFromTemplate('blank')">＋ 新建空白面板</button>
        </div>
        <div id="panelModeList" style="margin-top:8px;"></div>
      </div>

      <div id="panelEditorCard" class="card hidden">
        <div class="row" style="justify-content:space-between;">
          <h2 style="margin:0;">编辑自定义面板</h2>
          <button class="danger" onclick="deleteActivePanel()">删除此面板</button>
        </div>
        <div class="row" style="margin-top:8px;">
          <input id="panelNameInput" type="text" placeholder="面板名称，如：客厅看剧遥控" oninput="onPanelNameChange(this.value)" />
          <button class="green" onclick="savePanelModes()">保存并同步到小程序</button>
        </div>

        <h3>添加控件到面板</h3>
        <div class="chip-row">
          <span class="chip" onclick="addPanelBlock('touchpad')">＋ 触控板</span>
          <span class="chip" onclick="addPanelBlock('airmouse')">＋ 体感飞鼠</span>
          <span class="chip" onclick="addPanelBlock('sendtext')">＋ 手机打字框</span>
          <span class="chip" onclick="addPanelBlock('dpad')">＋ 方向键 + 确定</span>
          <span class="chip" onclick="addPanelBlock('volume')">＋ 音量加减静音</span>
        </div>

        <div class="editor-box">
          <span class="field-label">添加一颗「安卓 / 电视常用动作」按钮</span>
          <div class="row">
            <select id="panelActionSelect"></select>
            <button class="ghost" onclick="addPanelActionButton()">＋ 加入按钮</button>
          </div>
        </div>

        <div class="editor-box">
          <span class="field-label">添加一颗「一键打开本机 / 电视 App」按钮</span>
          <div class="row">
            <select id="panelAppSelect"></select>
            <button class="ghost" onclick="addPanelAppButton()">＋ 加入打开 App</button>
          </div>
        </div>

        <h3>当前面板里的控件（按顺序排列）</h3>
        <div id="panelBlocksList"></div>
      </div>

      <div class="card">
        <h3>面板配置导出 / 导入（.json）</h3>
        <div class="row">
          <button class="sec" onclick="exportPanelModesFile()">下载小程序面板配置 (.json)</button>
          <input id="panelImportInput" type="file" accept=".json,application/json" style="flex:1;" onchange="importPanelModesFile(this)" />
        </div>
      </div>
    </div>

    <!-- ============ TAB 3: BACKUP & CLI ============ -->
    <div id="tab-backup" class="col hidden" style="margin-top:12px;">
      <div class="card">
        <h2>实体遥控器完整备份与迁移（含照片）</h2>
        <p class="hint">备份文件包含所有实体遥控器的按键、应用专属层与照片，严格不含语音 API 密钥与配对码。</p>
        <div class="row" style="margin-bottom:12px;">
          <button class="green" onclick="downloadBackup()">下载完整配置备份 (.json)</button>
        </div>
        <div style="border-top:1px solid var(--line); padding-top:12px;">
          <div class="field-label">上传其他手机导出的配置备份</div>
          <input id="fileInput" type="file" accept=".json,application/json" />
          <div class="row" style="margin-top:8px;">
            <select id="modeSelect">
              <option value="merge">合并导入（保留本机已有遥控器）</option>
              <option value="replace">完全覆盖（替换为这份备份）</option>
            </select>
            <button id="uploadBtn" onclick="uploadBackup()">上传并立即生效</button>
          </div>
        </div>
      </div>

      <div class="card">
        <h2>命令行 / CLI 接口（curl）</h2>
        <p class="hint">适合在电脑终端或脚本里自动备份和迁移：</p>
        <pre id="cliBox"></pre>
      </div>
    </div>
  </div>
</div>

<script>
const ANDROID_PANEL_ACTIONS = [
  { id: 'back', label: '返回上一页', kind: 'common' },
  { id: 'home', label: '回到桌面', kind: 'common' },
  { id: 'recents', label: '最近任务 / 切换应用', kind: 'common' },
  { id: 'scroll_down', label: '下滑翻页 / 下一条', kind: 'common' },
  { id: 'scroll_up', label: '上滑翻页 / 上一条', kind: 'common' },
  { id: 'swipe_left', label: '向左滑屏', kind: 'common' },
  { id: 'swipe_right', label: '向右滑屏', kind: 'common' },
  { id: 'double_tap_like', label: '双击屏幕中心（点赞）', kind: 'common' },
  { id: 'tap_center', label: '单击屏幕中心（播停）', kind: 'common' },
  { id: 'cursor_toggle', label: '开关虚拟鼠标', kind: 'common' },
  { id: 'box_nav_toggle', label: '开关框选导航', kind: 'common' },
  { id: 'hud_toggle', label: '开关按键速查浮层', kind: 'common' },
  { id: 'play_pause', label: '播放 / 暂停', kind: 'common' },
  { id: 'previous_track', label: '上一首', kind: 'common' },
  { id: 'next_track', label: '下一首', kind: 'common' },
  { id: 'volume_up', label: '音量 +', kind: 'common' },
  { id: 'volume_down', label: '音量 −', kind: 'common' },
  { id: 'mute', label: '静音', kind: 'common' },
  { id: 'notifications', label: '下拉通知栏', kind: 'common' },
  { id: 'quick_settings', label: '下拉控制中心', kind: 'common' },
  { id: 'screenshot', label: '系统截屏', kind: 'common' },
  { id: 'lock_screen', label: '立即锁屏', kind: 'common' },
  { id: 'system_settings', label: '打开系统设置', kind: 'common' },
];

let detail = null;
let selectedRemoteId = null;
let editingBinding = null;
let editorActiveSlot = 'Single'; // 'Single' | 'Double' | 'Long'
let pendingPin = null;
let learnTimer = null;
let learnLastSeq = 0;
let batchPhotoLearn = false;
let batchRecordedCount = 0;
let batchSaving = false;
let loadedPhotoRemoteKey = '';
let photoCacheBust = 1;
let canvasFilterMode = 'auto'; // 'auto' | 'mapped' | 'all'
const TV_NAV_KEYCODES = [19, 20, 21, 22, 23, 66, 4];

let panelBundle = { v: 1, app: 'feishu-remote', custom_modes: [], mode_overlays: {} };
let activePanelKey = null;

function token() { return document.getElementById('tokenInput').value.trim(); }
function showMsg(text, isErr) {
  const el = document.getElementById('banner');
  el.textContent = text;
  el.className = 'msg show ' + (isErr ? 'err' : 'ok');
}
function esc(s) {
  return String(s == null ? '' : s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

function switchTab(name) {
  ['remotes','panels','backup'].forEach(t => {
    document.getElementById('tab-' + t).classList.toggle('hidden', t !== name);
    document.getElementById('tabBtn-' + t).classList.toggle('active', t === name);
  });
}

async function apiFetch(path, opts) {
  const t = token();
  if (!t) throw new Error('请先填写配对码');
  const sep = path.includes('?') ? '&' : '?';
  const res = await fetch(path + sep + 'token=' + encodeURIComponent(t), opts || {});
  const text = await res.text();
  let data = null;
  try { data = JSON.parse(text); } catch (_) {}
  if (!res.ok || (data && data.ok === false)) {
    throw new Error((data && data.message) || ('请求失败 (HTTP ' + res.status + ')'));
  }
  return data || { ok: true };
}

function updateCliHint() {
  const t = token() || '<配对码>';
  const origin = location.origin;
  document.getElementById('cliBox').textContent =
    '# 导出完整配置备份（含遥控器照片）\n' +
    'curl -fsSL "' + origin + '/api/backup?token=' + t + '" -o 10remotehub-backup.json\n\n' +
    '# 推送备份并合并导入到这台设备（覆盖请把 merge 改为 replace）\n' +
    'curl -fsSL -X POST -H "Content-Type: application/json" \\\n' +
    '  --data-binary @10remotehub-backup.json \\\n' +
    '  "' + origin + '/api/backup?token=' + t + '&mode=merge"';
}

async function connectAll() {
  try {
    detail = await apiFetch('/api/remotes');
    const pm = await apiFetch('/api/panel-modes');
    if (pm.modes) panelBundle = pm.modes;
    if (!Array.isArray(panelBundle.custom_modes)) panelBundle.custom_modes = [];
    if (!panelBundle.mode_overlays || typeof panelBundle.mode_overlays !== 'object') panelBundle.mode_overlays = {};
    if (!selectedRemoteId || !(detail.remotes || []).some(r => r.id === selectedRemoteId)) {
      selectedRemoteId = detail.activeRemoteId || (detail.remotes && detail.remotes[0] && detail.remotes[0].id) || null;
    }
    if (!activePanelKey && panelBundle.custom_modes.length > 0) {
      activePanelKey = panelBundle.custom_modes[0].key;
    }
    document.getElementById('mainArea').classList.remove('hidden');
    renderHeader();
    renderRemotes();
    renderPanels();
    updateCliHint();
    showMsg('已连接到 ' + (detail.deviceName || '设备') + '（' + ((detail.remotes || []).length) + ' 只实体遥控器）。', false);
  } catch (e) {
    showMsg(e.message || '连接失败', true);
  }
}

function renderHeader() {
  const badges = document.getElementById('deviceBadges');
  badges.classList.remove('hidden');
  badges.innerHTML =
    '<span class="badge blue">' + esc(detail.deviceName || '安卓设备') + ' · v' + esc(detail.appVersion || '') + '</span>' +
    '<span class="badge">' + (detail.isTvMode ? '电视 / 盒子模式' : '手机 / 平板模式') + '</span>' +
    '<span class="badge ' + (detail.accessibilityEnabled ? 'ok' : 'warn') + '">' + (detail.accessibilityEnabled ? '无障碍已开启' : '无障碍未开启') + '</span>' +
    '<span class="badge ' + (detail.remappingEnabled ? 'ok' : 'warn') + '">' + (detail.remappingEnabled ? '改键生效中' : '改键已暂停') + '</span>' +
    '<span class="badge ' + (detail.autoStartOnBoot ? 'ok' : '') + '">' + (detail.autoStartOnBoot ? '开机自启：开' : '开机自启：关') + '</span>';
  document.getElementById('remapBtn').textContent = detail.remappingEnabled ? '暂停改键' : '开启改键';
  const autoBtn = document.getElementById('autoStartBtn');
  if (autoBtn) autoBtn.textContent = detail.autoStartOnBoot ? '关闭开机自启' : '开启开机自启';
  const a11yBox = document.getElementById('a11yTvHelp');
  if (a11yBox) {
    if (!detail.accessibilityEnabled) {
      const host = location.hostname || '<电视IP>';
      const d = String.fromCharCode(36);
      const cmd = 'adb connect ' + host + ':5555 && adb shell \'PREV=' + d + '(settings get secure enabled_accessibility_services); ' +
        'SVC=org.remotehub.android/org.remotehub.android.service.RemoteAccessibilityService; ' +
        'case ":' + d + 'PREV:" in *":' + d + 'SVC:"*) ;; *) [ -z "' + d + 'PREV" ] || [ "' + d + 'PREV" = "null" ] && NEW="' + d + 'SVC" || NEW="' + d + 'PREV:' + d + 'SVC"; ' +
        'settings put secure enabled_accessibility_services "' + d + 'NEW"; esac; settings put secure accessibility_enabled 1\'';
      document.getElementById('adbA11yPre').textContent = cmd;
      a11yBox.classList.remove('hidden');
    } else {
      a11yBox.classList.add('hidden');
    }
  }
}

async function enableA11yViaLocalAdb() {
  const btn = document.getElementById('adbAutoBtn');
  const st = document.getElementById('adbAutoStatus');
  if (btn) { btn.disabled = true; btn.textContent = '正在请求电视授权…'; }
  if (st) {
    st.classList.remove('hidden');
    st.textContent = '正在连接电视本机 ADB (5555)… 请留意电视大屏，如果弹出「允许调试吗？」，拿遥控器勾选「一律允许」并点「允许」！';
  }
  try {
    const res = await fetch('/api/adb/enable-accessibility?token=' + encodeURIComponent(token()), {
      method: 'POST',
      headers: {'Content-Type':'application/json'},
      body: '{}',
    });
    const data = await res.json();
    if (st) st.textContent = data.message || (data.ok ? '已成功开启无障碍！' : '开启未成功');
    showMsg(data.message || (data.ok ? '已开启无障碍' : '开启失败'), !data.ok);
    if (data.ok) {
      setTimeout(() => connectAll(), 600);
    }
  } catch (e) {
    if (st) st.textContent = '请求失败：' + e.message;
    showMsg('请求失败：' + e.message, true);
  } finally {
    if (btn) { btn.disabled = false; btn.textContent = '⚡ 一键开启电视无障碍（免命令行）'; }
  }
}

async function toggleAutoStart() {
  if (!detail) return;
  try {
    await apiFetch('/api/control', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({action:'set_autostart', enabled: !detail.autoStartOnBoot}) });
    await connectAll();
    showMsg(detail.autoStartOnBoot ? '已开启开机自动启动（重启电视自动拉起后台）。' : '已关闭开机自动启动。', false);
  } catch (e) { showMsg(e.message, true); }
}

function copyAdbA11yCmd() {
  const txt = (document.getElementById('adbA11yPre') || {}).textContent || '';
  if (!txt) return;
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(txt).then(() => showMsg('已复制安全 ADB 无障碍授权命令。', false)).catch(() => showMsg('请手动长按复制上方命令。', false));
  } else {
    showMsg('请手动长按复制上方命令。', false);
  }
}

function currentRemote() {
  return (detail && detail.remotes || []).find(r => r.id === selectedRemoteId) || null;
}

function renderDetectedDevices() {
  const box = document.getElementById('detectedDeviceList');
  if (!box) return;
  const detected = (detail && detail.detectedDevices) || [];
  const remotes = (detail && detail.remotes) || [];
  if (detected.length === 0) {
    box.innerHTML = '<div class="hint" style="padding:6px 0;">暂未检测到外接 USB 接收器或蓝牙遥控器。请先把 USB 接收器插到电视/手机，或先在系统蓝牙里配对遥控器，再点右上角「刷新扫描」。</div>';
    return;
  }
  box.innerHTML = detected.map((d, idx) => {
    const existing = remotes.find(r =>
      (d.deviceAddress && r.deviceAddress && r.deviceAddress.toLowerCase() === d.deviceAddress.toLowerCase()) ||
      (r.transport === d.transport && (r.deviceName === d.deviceName || r.name === d.name))
    );
    const badgeCls = d.connected ? 'ok' : 'blue';
    const badgeTxt = d.status || (d.transport === 'usb' ? 'USB 已插入' : '蓝牙已配对');
    const actionBtn = existing
      ? '<button class="sec" style="padding:7px 12px; font-size:12px;" onclick="selectRemoteForEdit(\'' + esc(existing.id) + '\')">已添加 · 去配置</button>'
      : '<button class="green" style="padding:7px 12px; font-size:12px;" onclick="addDetectedDevice(' + idx + ')">＋ 添加并开始配置</button>';
    return '<div class="item">' +
      '<div style="flex:1;">' +
        '<div class="item-title">' + esc(d.name || '外接遥控器') + ' <span class="badge ' + badgeCls + '">' + esc(badgeTxt) + '</span></div>' +
        '<div class="item-sub">' + esc(d.detail || (d.transport === 'usb' ? 'USB 接收器' : '蓝牙设备')) + '</div>' +
      '</div>' +
      '<div class="row">' + actionBtn + '</div>' +
    '</div>';
  }).join('');
}

async function refreshDetectedDevices() {
  showMsg('正在重新扫描电视/手机已连接的 USB 与蓝牙遥控器…', false);
  await connectAll();
  const count = ((detail && detail.detectedDevices) || []).length;
  showMsg(count > 0 ? ('扫描完成，共发现 ' + count + ' 台遥控器硬件。') : '暂未扫描到外接 USB 或蓝牙遥控器，请检查是否插紧。', false);
}

async function addDetectedDevice(idx) {
  const detected = (detail && detail.detectedDevices) || [];
  const d = detected[idx];
  if (!d) return;
  try {
    const res = await apiFetch('/api/remotes/create', {
      method: 'POST',
      headers: {'Content-Type':'application/json'},
      body: JSON.stringify({
        name: d.name || '我的遥控器',
        transport: d.transport || 'usb',
        deviceName: d.deviceName || d.name || '',
        deviceAddress: d.deviceAddress || '',
      }),
    });
    if (res.remote && res.remote.id) selectedRemoteId = res.remote.id;
    await connectAll();
    showMsg('已添加「' + (d.name || '遥控器') + '」，现在可以直接上传照片并按实体键录键！', false);
    const card = document.getElementById('activeRemoteCard');
    if (card) card.scrollIntoView({ behavior: 'smooth', block: 'start' });
  } catch (e) { showMsg(e.message, true); }
}

function renderRemotes() {
  renderDetectedDevices();
  const listEl = document.getElementById('remoteList');
  const remotes = (detail && detail.remotes) || [];
  if (remotes.length === 0) {
    listEl.innerHTML = '<div class="hint">还没有已保存的遥控器配置——在上方「已检测到的遥控器硬件」里直接点「＋ 添加并开始配置」即可。</div>';
  } else {
    listEl.innerHTML = remotes.map(r => {
      const isActive = r.id === detail.activeRemoteId;
      const isSel = r.id === selectedRemoteId;
      const tr = r.transport === 'usb' ? 'USB 接收器' : '蓝牙';
      return '<div class="item' + (isSel ? ' active' : '') + '">' +
        '<div style="flex:1; cursor:pointer;" onclick="selectRemoteForEdit(\'' + esc(r.id) + '\')">' +
          '<div class="item-title">' + esc(r.name) +
            (isActive ? ' <span class="badge ok">当前启用</span>' : '') +
            (isSel && !isActive ? ' <span class="badge blue">编辑中</span>' : '') +
          '</div>' +
          '<div class="item-sub">' + tr + ' · ' + (r.bindings || []).length + ' 个按键 · ' + (r.appLayers || []).length + ' 个应用层' + (r.hasPhoto ? ' · 有照片' : '') + '</div>' +
        '</div>' +
        '<div class="row">' +
          (!isActive ? '<button class="ghost" onclick="activateRemote(\'' + esc(r.id) + '\')">启用</button>' : '') +
          '<button class="sec" style="padding:7px 10px; font-size:12px;" onclick="selectRemoteForEdit(\'' + esc(r.id) + '\')">配置</button>' +
        '</div>' +
      '</div>';
    }).join('');
  }

  const cur = currentRemote();
  const card = document.getElementById('activeRemoteCard');
  if (!cur) { card.classList.add('hidden'); return; }
  card.classList.remove('hidden');
  document.getElementById('activeRemoteTitle').textContent = cur.name + '（' + (cur.transport === 'usb' ? 'USB' : '蓝牙') + '）';

  const photoWrap = document.getElementById('photoWrap');
  const photoUploadBox = document.getElementById('photoUploadEmptyBox');
  const changePhotoBtn = document.getElementById('changePhotoBtn');
  if (cur.hasPhoto) {
    photoWrap.classList.remove('hidden');
    if (photoUploadBox) photoUploadBox.classList.add('hidden');
    if (changePhotoBtn) changePhotoBtn.classList.remove('hidden');
    const photoKey = cur.id + ':' + photoCacheBust;
    if (loadedPhotoRemoteKey !== photoKey) {
      loadedPhotoRemoteKey = photoKey;
      document.getElementById('remotePhotoImg').src = '/api/remote-photo?id=' + encodeURIComponent(cur.id) + '&token=' + encodeURIComponent(token()) + '&v=' + photoCacheBust;
    }
    renderVisualRemoteCanvas(cur);
  } else {
    photoWrap.classList.add('hidden');
    if (photoUploadBox) photoUploadBox.classList.remove('hidden');
    if (changePhotoBtn) changePhotoBtn.classList.add('hidden');
    loadedPhotoRemoteKey = '';
    if (batchPhotoLearn) stopKeyLearn();
  }
  syncLearnControlsUi();

  // Fill installed apps for layers & panels
  const apps = detail.installedApps || [];
  const appOpts = apps.map(a => '<option value="' + esc(a.packageName) + '">' + esc(a.label) + ' (' + esc(a.packageName) + ')</option>').join('');
  document.getElementById('newLayerAppSelect').innerHTML = appOpts || '<option value="">未读取到应用列表</option>';

  // Bindings list: when photo exists, pinned keys already show as left/right callout cards with leader lines!
  const bList = document.getElementById('bindingList');
  const bindings = cur.bindings || [];
  const unpinned = cur.hasPhoto ? bindings.filter(b => b.posX == null || b.posY == null) : bindings;
  if (bindings.length === 0) {
    bList.innerHTML = cur.hasPhoto
      ? '<div class="hint" style="text-align:center;">还没有录入按键。点上方绿色「📷 开启批量点图录键」，然后依次「点照片位置 → 按实体遥控器」即可快速录完全部按键。</div>'
      : '<div class="hint">还没有录入按键。建议先上传一张遥控器照片体验点图录键与引线视图，或直接点上方绿色「开始连续录键（无照片）」。</div>';
  } else if (cur.hasPhoto && unpinned.length === 0) {
    bList.innerHTML = '<details style="margin-top:4px;"><summary style="cursor:pointer; font-size:12px; color:var(--muted);">查看全部 ' + bindings.length + ' 颗按键文字清单（备用）</summary>' +
      bindings.map(b => renderBindingListRow(b)).join('') + '</details>';
  } else {
    const header = cur.hasPhoto ? '<div class="field-label" style="margin-top:6px;">尚未标照片位置的按键（' + unpinned.length + '）</div>' : '';
    bList.innerHTML = header + unpinned.map(b => renderBindingListRow(b)).join('');
  }

  // Layers list & copy-source dropdown
  const lList = document.getElementById('layerList');
  const copySel = document.getElementById('newLayerCopyFromSelect');
  const layers = cur.appLayers || [];
  if (copySel) {
    if (layers.length === 0) {
      copySel.classList.add('hidden');
      copySel.innerHTML = '<option value="">初始设置：空白（继承全局）</option>';
    } else {
      const prevVal = copySel.value;
      copySel.classList.remove('hidden');
      copySel.innerHTML = '<option value="">初始设置：空白（继承全局）</option>' +
        layers.map(l => {
          const cnt = Object.keys(l.overrides || {}).length;
          return '<option value="' + esc(l.id) + '">复制「' + esc(l.appName || l.packageName) + '」(' + cnt + ' 键)</option>';
        }).join('');
      if (prevVal && layers.some(l => l.id === prevVal)) copySel.value = prevVal;
    }
  }
  if (layers.length === 0) {
    lList.innerHTML = '<div class="hint" style="margin-top:6px;">暂无应用专属层（添加后可在打开指定电视/手机 App 时自动切换按键方案，或设为暂停改键让原键直通）。</div>';
  } else {
    lList.innerHTML = layers.map(l => {
      const pt = !!l.passthrough;
      const statusText = pt ? '已设暂停改键（原键直通）' : (Object.keys(l.overrides || {}).length + ' 个定制键');
      return '<div class="item"><div><div class="item-title">' + esc(l.appName || l.packageName) +
        (pt ? ' <span class="badge">暂停改键</span>' : '') + '</div>' +
        '<div class="item-sub">' + esc(l.packageName) + ' · ' + statusText + '</div></div>' +
        '<div class="row" style="gap:6px;flex-wrap:nowrap;">' +
        '<button class="ghost" data-layer-id="' + esc(l.id) + '" onclick="toggleLayerPassthrough(this.dataset.layerId)">' + (pt ? '恢复改键' : '暂停改键') + '</button>' +
        '<button class="ghost" data-layer-id="' + esc(l.id) + '" onclick="prepareCopyAppLayer(this.dataset.layerId)">复制</button>' +
        '<button class="danger" data-layer-id="' + esc(l.id) + '" onclick="deleteLayer(this.dataset.layerId)">删除</button>' +
        '</div></div>';
    }).join('');
  }
}

function bindingActionSummary(b) {
  const parts = [];
  if (b.single && b.single.action !== 'none') parts.push('单击: ' + b.single.summary);
  if (b.doubleTap && b.doubleTap.action !== 'none') parts.push('双击: ' + b.doubleTap.summary);
  if (b.longPress && b.longPress.action !== 'none') parts.push('长按: ' + b.longPress.summary);
  return { parts, configured: parts.length > 0, text: parts.length ? parts.join(' · ') : '点此设置功能 ›' };
}

function renderBindingListRow(b) {
  const sum = bindingActionSummary(b);
  return '<div class="item">' +
    '<div><div class="item-title">' + esc(b.keyName) + ' <span class="badge">' + esc(b.trigger) + '</span></div>' +
    '<div class="item-sub">' + esc(sum.configured ? sum.text : '已录键，尚未设置动作') + '</div></div>' +
    '<button class="ghost" onclick="editBindingById(\'' + esc(b.id) + '\')">修改</button>' +
  '</div>';
}

function setCanvasFilter(mode) {
  canvasFilterMode = mode;
  const cur = currentRemote();
  if (cur && cur.hasPhoto) renderVisualRemoteCanvas(cur);
}

function renderVisualRemoteCanvas(cur) {
  const pinned = (cur.bindings || []).filter(b => b.posX != null && b.posY != null);
  const activeId = editingBinding ? editingBinding.id : null;
  const mappedPinned = pinned.filter(b => bindingActionSummary(b).configured);

  // Filter pill bar: when there are many pins (>14) and some are configured, default cleanly to 'mapped'
  // (while keeping ALL dots clickable on the photo so you can tap any gray dot to configure it immediately!)
  const effectiveMode = (canvasFilterMode === 'auto')
    ? ((pinned.length > 14 && mappedPinned.length > 0 && !batchPhotoLearn) ? 'mapped' : 'all')
    : canvasFilterMode;
  const filterBar = document.getElementById('canvasFilterBar');
  if (filterBar) {
    if (pinned.length > 0 && mappedPinned.length > 0 && mappedPinned.length < pinned.length) {
      filterBar.classList.remove('hidden');
      filterBar.innerHTML =
        '<span class="chip' + (effectiveMode === 'mapped' ? ' active' : '') + '" onclick="setCanvasFilter(\'mapped\')">只看已配功能引线 (' + mappedPinned.length + ')</span>' +
        '<span class="chip' + (effectiveMode === 'all' ? ' active' : '') + '" onclick="setCanvasFilter(\'all\')">全部按键引线 (' + pinned.length + ')</span>';
    } else {
      filterBar.classList.add('hidden');
      filterBar.innerHTML = '';
    }
  }

  // 1. Pins on photo (ALWAYS render all pins so every recorded button is clickable on the photo!)
  const pinsEl = document.getElementById('photoPins');
  let pinHtml = pinned.map(b => {
    const sum = bindingActionSummary(b);
    const cls = 'pin' + (!sum.configured ? ' unmapped' : '') + (activeId && activeId === b.id ? ' selected' : '');
    return '<div class="' + cls + '" data-bid="' + esc(b.id) + '" title="' + esc(b.keyName) + '" ' +
      'style="left:' + (b.posX * 100) + '%; top:' + (b.posY * 100) + '%;" ' +
      'onclick="onPinClick(event, \'' + esc(b.id) + '\')"></div>';
  }).join('');
  if (pendingPin) {
    pinHtml += '<div class="pin pending" style="left:' + (pendingPin.x * 100) + '%; top:' + (pendingPin.y * 100) + '%;"></div>';
  }
  pinsEl.innerHTML = pinHtml;

  // 2. Smart balanced left/right callout assignment (center-column buttons distribute evenly!)
  const shown = (effectiveMode === 'mapped')
    ? pinned.filter(b => bindingActionSummary(b).configured || (activeId && b.id === activeId))
    : pinned.slice();
  const sorted = shown.slice().sort((a, b) => a.posY - b.posY || a.posX - b.posX);
  const leftItems = [];
  const rightItems = [];
  sorted.forEach(b => {
    if (b.posX < 0.42) {
      leftItems.push(b);
    } else if (b.posX > 0.58) {
      rightItems.push(b);
    } else {
      if (leftItems.length <= rightItems.length) leftItems.push(b);
      else rightItems.push(b);
    }
  });
  const renderCard = (b) => {
    const sum = bindingActionSummary(b);
    const cls = 'callout-card' + (sum.configured ? ' configured' : ' unmapped') + (activeId && activeId === b.id ? ' active' : '');
    return '<div class="' + cls + '" data-bid="' + esc(b.id) + '" onclick="editBindingById(\'' + esc(b.id) + '\')">' +
      '<div class="callout-title">' + esc(b.keyName) + '</div>' +
      (sum.configured
        ? '<div class="callout-sub">' + esc(sum.text) + '</div>'
        : '<div class="callout-sub empty">未设动作 · 点击配置</div>') +
    '</div>';
  };
  document.getElementById('calloutLeft').innerHTML = leftItems.map(renderCard).join('');
  document.getElementById('calloutRight').innerHTML = rightItems.map(renderCard).join('');
  scheduleLeaderLines();
}

let leaderRaf = null;
function scheduleLeaderLines() {
  if (leaderRaf) cancelAnimationFrame(leaderRaf);
  leaderRaf = requestAnimationFrame(() => {
    leaderRaf = null;
    drawLeaderLines();
  });
}

function drawLeaderLines() {
  const canvas = document.getElementById('remoteCanvas');
  const stage = document.getElementById('photoStage');
  const svg = document.getElementById('leaderSvg');
  if (!canvas || !stage || !svg || canvas.offsetParent === null) return;
  const cRect = canvas.getBoundingClientRect();
  const sRect = stage.getBoundingClientRect();
  if (cRect.width <= 0 || cRect.height <= 0) return;
  const activeId = editingBinding ? editingBinding.id : null;
  const cards = canvas.querySelectorAll('.callout-card[data-bid]');
  const cur = currentRemote();
  const byId = {};
  ((cur && cur.bindings) || []).forEach(b => { byId[b.id] = b; });

  const stageLeft = sRect.left - cRect.left;
  const stageRight = sRect.right - cRect.left;

  let paths = '';
  cards.forEach(cardEl => {
    const bid = cardEl.getAttribute('data-bid');
    const pinEl = canvas.querySelector('.pin[data-bid="' + bid + '"]');
    if (!pinEl) return;
    const pRect = pinEl.getBoundingClientRect();
    const kRect = cardEl.getBoundingClientRect();
    const px = pRect.left + pRect.width / 2 - cRect.left;
    const py = pRect.top + pRect.height / 2 - cRect.top;
    const isLeft = cardEl.parentElement && cardEl.parentElement.classList.contains('left');
    const cx = (isLeft ? kRect.right : kRect.left) - cRect.left;
    const cy = kRect.top + kRect.height / 2 - cRect.top;
    // Exit horizontally out of the remote body to the gutter, then smoothly curve to the card anchor!
    const exitX = isLeft ? (stageLeft - 3) : (stageRight + 3);
    const midX = (exitX + cx) / 2;
    const b = byId[bid];
    const configured = b ? bindingActionSummary(b).configured : false;
    const isActive = activeId && activeId === bid;
    const stroke = isActive ? '#0a84ff' : (configured ? '#3b82f6' : '#94a3b8');
    const opacity = isActive ? '1' : (configured ? '0.82' : '0.52');
    const sw = isActive ? '2.4' : (configured ? '1.5' : '1.15');
    const dash = (!configured && !isActive) ? ' stroke-dasharray="3 3"' : '';
    paths += '<path d="M ' + px.toFixed(1) + ' ' + py.toFixed(1) +
      ' L ' + exitX.toFixed(1) + ' ' + py.toFixed(1) +
      ' C ' + midX.toFixed(1) + ' ' + py.toFixed(1) + ', ' + midX.toFixed(1) + ' ' + cy.toFixed(1) + ', ' + cx.toFixed(1) + ' ' + cy.toFixed(1) + '"' +
      ' fill="none" stroke="' + stroke + '" stroke-opacity="' + opacity + '" stroke-width="' + sw + '"' + dash + ' stroke-linecap="round" />' +
      '<circle cx="' + cx.toFixed(1) + '" cy="' + cy.toFixed(1) + '" r="' + (isActive ? '3.5' : '2.4') + '" fill="' + stroke + '" fill-opacity="' + opacity + '" />';
  });
  svg.setAttribute('viewBox', '0 0 ' + Math.round(cRect.width) + ' ' + Math.round(cRect.height));
  svg.innerHTML = paths;
}
window.addEventListener('resize', scheduleLeaderLines);

function triggerChangePhoto() {
  const input = document.getElementById('photoFileInput');
  if (input) input.click();
}

function syncLearnControlsUi() {
  const cur = currentRemote();
  const hasPhoto = !!(cur && cur.hasPhoto);
  const btn = document.getElementById('learnBtn');
  const banner = document.getElementById('learnBanner');
  const stage = document.getElementById('photoStage');
  const hint = document.getElementById('canvasHint');
  if (!btn || !banner) return;

  if (batchPhotoLearn && hasPhoto) {
    btn.textContent = '✅ 完成批量录键' + (batchRecordedCount > 0 ? ('（已录 ' + batchRecordedCount + ' 颗）') : '');
    btn.className = 'danger';
    banner.classList.remove('hidden');
    if (stage) stage.classList.add('batch-active');
    if (pendingPin) {
      banner.className = 'learn-banner step2';
      banner.textContent = '第 2 步：已标好绿色圆点！请拿起手里实体遥控器，按一下对应的按键（自动保存并继续下一颗）…';
    } else {
      banner.className = 'learn-banner';
      banner.textContent = batchRecordedCount > 0
        ? ('已连续录入 ' + batchRecordedCount + ' 颗键！第 1 步：直接轻点照片上的下一颗按键位置（录完点上方「完成批量录键」）。')
        : '第 1 步：请先轻点下方遥控器照片上的一颗按键位置，然后再按手里对应的实体遥控器键。';
    }
    if (hint) hint.textContent = '批量录键中：点照片选位置 → 按实体键自动入库 → 直接点下一颗，无需反复点开始/保存！';
  } else if (learnTimer && !hasPhoto) {
    btn.textContent = '停止连续录键';
    btn.className = 'danger';
    banner.classList.remove('hidden');
    banner.className = 'learn-banner step2';
    banner.textContent = '正在监听实体遥控器按键… 直接拿起遥控器按一下想配置的键即可。';
    if (stage) stage.classList.remove('batch-active');
  } else {
    btn.textContent = hasPhoto ? '📷 开启批量点图录键' : '开始连续录键（无照片）';
    btn.className = 'green';
    banner.classList.add('hidden');
    if (stage) stage.classList.remove('batch-active');
    if (hint) hint.textContent = '点左右标签卡片或图上蓝点可直接修改按键功能；点上方「📷 开启批量点图录键」可连续点图录多颗键。';
  }
}

function onPinClick(ev, bindingId) {
  ev.stopPropagation();
  if (batchPhotoLearn) {
    // Allow re-positioning / re-recording on the same visual spot during batch mode
    onPhotoTap(ev);
    return;
  }
  editBindingById(bindingId);
}

function onPhotoTap(ev) {
  const cur = currentRemote();
  if (!cur || !cur.hasPhoto) return;
  if (!batchPhotoLearn) {
    showMsg('请先点上方绿色「📷 开启批量点图录键」再点照片录键；如果想改已录按键，直接点左右引线标签或图上圆点即可。', false);
    return;
  }
  const img = document.getElementById('remotePhotoImg');
  const rect = img.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return;
  const nx = Math.max(0.03, Math.min(0.97, (ev.clientX - rect.left) / rect.width));
  const ny = Math.max(0.03, Math.min(0.97, (ev.clientY - rect.top) / rect.height));
  pendingPin = { x: nx, y: ny };
  renderVisualRemoteCanvas(cur);
  syncLearnControlsUi();
  showMsg('已标好绿点，请现在按一下手里实体遥控器对应的按键！', false);
}

function selectRemoteForEdit(id) {
  if (learnTimer || batchPhotoLearn) stopKeyLearn();
  selectedRemoteId = id;
  pendingPin = null;
  loadedPhotoRemoteKey = '';
  closeBindingEditor();
  renderRemotes();
}

async function activateRemote(id) {
  try {
    await apiFetch('/api/control', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({action:'select_remote', id}) });
    await connectAll();
  } catch (e) { showMsg(e.message, true); }
}

async function toggleRemapping() {
  if (!detail) return;
  try {
    await apiFetch('/api/control', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({action:'set_remapping', enabled: !detail.remappingEnabled}) });
    await connectAll();
  } catch (e) { showMsg(e.message, true); }
}

async function createRemote() {
  const name = document.getElementById('newRemoteName').value.trim() || '我的遥控器';
  const transport = document.getElementById('newRemoteTransport').value;
  try {
    const res = await apiFetch('/api/remotes/create', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({name, transport}) });
    document.getElementById('newRemoteName').value = '';
    if (res.remote && res.remote.id) selectedRemoteId = res.remote.id;
    await connectAll();
    showMsg('已新建遥控器「' + name + '」。', false);
  } catch (e) { showMsg(e.message, true); }
}

async function deleteCurrentRemote() {
  const cur = currentRemote();
  if (!cur || !confirm('确定删除遥控器「' + cur.name + '」吗？')) return;
  try {
    await apiFetch('/api/remotes/delete', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({id: cur.id}) });
    selectedRemoteId = null;
    await connectAll();
  } catch (e) { showMsg(e.message, true); }
}

function compressPhotoForUpload(file, maxDim, quality) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error('读取照片失败'));
    reader.onload = function() {
      const rawDataUrl = reader.result;
      const img = new Image();
      img.onload = function() {
        try {
          let w = img.naturalWidth || img.width || 0;
          let h = img.naturalHeight || img.height || 0;
          if (!w || !h) return resolve({ dataUrl: rawDataUrl, mime: file.type || 'image/jpeg' });
          const scale = Math.min(1, maxDim / Math.max(w, h));
          const tw = Math.max(1, Math.round(w * scale));
          const th = Math.max(1, Math.round(h * scale));
          const canvas = document.createElement('canvas');
          canvas.width = tw;
          canvas.height = th;
          const ctx = canvas.getContext('2d');
          ctx.drawImage(img, 0, 0, tw, th);
          const compressed = canvas.toDataURL('image/jpeg', quality);
          if (compressed && compressed.length < rawDataUrl.length) {
            resolve({ dataUrl: compressed, mime: 'image/jpeg' });
          } else {
            resolve({ dataUrl: rawDataUrl, mime: file.type || 'image/jpeg' });
          }
        } catch (_) {
          resolve({ dataUrl: rawDataUrl, mime: file.type || 'image/jpeg' });
        }
      };
      img.onerror = () => resolve({ dataUrl: rawDataUrl, mime: file.type || 'image/jpeg' });
      img.src = rawDataUrl;
    };
    reader.readAsDataURL(file);
  });
}

async function uploadRemotePhoto(input) {
  const cur = currentRemote();
  const file = input.files && input.files[0];
  if (!cur || !file) return;
  showMsg('正在压缩并上传遥控器照片（省流量防电视卡顿）…', false);
  try {
    const { dataUrl, mime } = await compressPhotoForUpload(file, 1080, 0.80);
    const kb = Math.max(1, Math.round((dataUrl.length * 0.75) / 1024));
    await apiFetch('/api/remotes/photo', {
      method: 'POST',
      headers: {'Content-Type':'application/json'},
      body: JSON.stringify({ id: cur.id, photoBase64: dataUrl, mime })
    });
    input.value = '';
    photoCacheBust += 1;
    loadedPhotoRemoteKey = '';
    await connectAll();
    showMsg('遥控器照片已上传并保存（压缩后约 ' + kb + ' KB）！现在点「📷 开启批量点图录键」即可连续点图录键。', false);
  } catch (e) { showMsg(e.message || '上传失败', true); }
}

async function toggleKeyLearn() {
  if (learnTimer || batchPhotoLearn) {
    await stopKeyLearn();
    return;
  }
  const cur = currentRemote();
  if (!cur) return;
  closeBindingEditor();
  pendingPin = null;
  batchRecordedCount = 0;
  batchPhotoLearn = !!cur.hasPhoto;
  try {
    const res = await apiFetch('/api/learn/start', { method: 'POST' });
    learnLastSeq = res.seq || 0;
    syncLearnControlsUi();
    if (cur.hasPhoto) {
      renderVisualRemoteCanvas(cur);
      showMsg('已开启批量点图录键：第 1 步先轻点照片上的按键，第 2 步再按手里实体键，会自动连续入库！', false);
    } else {
      showMsg('已开启录键监听：请直接按手里实体遥控器的按键。', false);
    }
    learnTimer = setInterval(async () => {
      if (batchSaving) return;
      try {
        const p = await apiFetch('/api/learn/poll');
        if (!p.key || p.seq <= learnLastSeq) return;
        learnLastSeq = p.seq;
        const activeCur = currentRemote();
        if (!activeCur) return;
        if (batchPhotoLearn && activeCur.hasPhoto) {
          if (!pendingPin) {
            showMsg('请先轻点一下照片上的按键位置（第 1 步），再按实体遥控器（第 2 步）！', true);
            return;
          }
          await autoSaveBatchLearnedKey(activeCur, p.key, pendingPin);
        } else {
          await stopKeyLearn();
          openBindingEditorWithKey(p.key);
          showMsg('收到实体遥控器按键：「' + p.key.keyName + '」，请为其选择动作后点保存。', false);
        }
      } catch (_) {}
    }, 320);
  } catch (e) {
    batchPhotoLearn = false;
    syncLearnControlsUi();
    showMsg(e.message, true);
  }
}

async function autoSaveBatchLearnedKey(cur, k, pin) {
  batchSaving = true;
  try {
    const existing = (cur.bindings || []).find(b =>
      (k.trigger && b.trigger === k.trigger) || (k.keyCode > 0 && b.keyCode === k.keyCode && b.scanCode === (k.scanCode || 0))
    );
    const payload = existing ? JSON.parse(JSON.stringify(existing)) : {
      id: '',
      keyCode: k.keyCode || 0,
      scanCode: k.scanCode || 0,
      trigger: k.trigger || '',
      keyName: k.keyName || '未命名按键',
      single: { action: 'none', param: '', paramLabel: '', sendEnter: false },
      doubleTap: { action: 'none', param: '', paramLabel: '', sendEnter: false },
      longPress: { action: 'none', param: '', paramLabel: '', sendEnter: false },
    };
    payload.posX = pin.x;
    payload.posY = pin.y;
    const savedName = payload.keyName || '未命名按键';
    await apiFetch('/api/bindings/save', {
      method: 'POST',
      headers: {'Content-Type':'application/json'},
      body: JSON.stringify({ remoteId: cur.id, binding: payload })
    });
    pendingPin = null;
    batchRecordedCount += 1;
    // Refresh remote bindings while keeping server key-learning active for next key!
    detail = await apiFetch('/api/remotes');
    const learnRes = await apiFetch('/api/learn/start', { method: 'POST' });
    learnLastSeq = learnRes.seq || learnLastSeq;
    renderRemotes();
    showMsg('已录入「' + savedName + '」（累计 ' + batchRecordedCount + ' 颗）！直接点照片上的下一颗按键继续，全部录完点「完成批量录键」再逐个点左右标签配功能。', false);
  } catch (e) {
    showMsg('自动录入失败：' + e.message, true);
  } finally {
    batchSaving = false;
  }
}

async function stopKeyLearn() {
  if (learnTimer) { clearInterval(learnTimer); learnTimer = null; }
  const wasBatch = batchPhotoLearn;
  const count = batchRecordedCount;
  batchPhotoLearn = false;
  pendingPin = null;
  syncLearnControlsUi();
  const cur = currentRemote();
  if (cur && cur.hasPhoto) renderVisualRemoteCanvas(cur);
  try { await apiFetch('/api/learn/stop', { method: 'POST' }); } catch (_) {}
  if (wasBatch && count > 0) {
    showMsg('已完成批量录键（共录入 ' + count + ' 颗）！现在直接点左右两侧的引线标签，逐个设置单击/双击/长按功能吧。', false);
  }
}

function openManualKeyEditor() {
  openBindingEditorWithKey({ keyCode: 0, scanCode: 0, trigger: 'hid:12:64', keyName: '菜单键' });
}

function editBindingById(id) {
  const cur = currentRemote();
  if (!cur) return;
  const b = (cur.bindings || []).find(x => x.id === id);
  if (b) openBindingEditorWithKey(b);
}

function slotFieldName(slot) {
  return slot === 'Double' ? 'doubleTap' : (slot === 'Long' ? 'longPress' : 'single');
}

function getEditorSlotSpec(slot) {
  if (!editingBinding) return { action: 'none', param: '', paramLabel: '', sendEnter: false };
  const f = slotFieldName(slot);
  if (!editingBinding[f]) editingBinding[f] = { action: 'none', param: '', paramLabel: '', sendEnter: false };
  return editingBinding[f];
}

function catalogLabelForAction(actionId) {
  const catalog = (detail && detail.actionsCatalog) || [];
  const found = catalog.find(a => a.id === actionId);
  return found ? found.label : actionId;
}

function specPreviewText(spec) {
  if (!spec || !spec.action || spec.action === 'none') return '';
  if (spec.action === 'launch_app') return '打开 ' + (spec.paramLabel || spec.param || '应用');
  if (spec.action === 'type_text') return '输入「' + (spec.param || '…') + '」';
  if (spec.action === 'key_combo') return '按键 ' + (spec.paramLabel || (spec.param || '快捷键').toUpperCase());
  if (spec.action === 'open_url') return '打开网页';
  return catalogLabelForAction(spec.action);
}

function openBindingEditorWithKey(k) {
  const cur = currentRemote();
  const existing = cur && (cur.bindings || []).find(b =>
    (k.id && b.id === k.id) || (k.trigger && b.trigger === k.trigger)
  );
  editingBinding = existing ? JSON.parse(JSON.stringify(existing)) : {
    id: '', keyCode: k.keyCode || 0, scanCode: k.scanCode || 0,
    trigger: k.trigger || '', keyName: k.keyName || '未命名按键',
    single: { action: 'none', param: '', paramLabel: '', sendEnter: false },
    doubleTap: { action: 'none', param: '', paramLabel: '', sendEnter: false },
    longPress: { action: 'none', param: '', paramLabel: '', sendEnter: false },
    posX: pendingPin ? pendingPin.x : null, posY: pendingPin ? pendingPin.y : null
  };
  if (pendingPin) {
    editingBinding.posX = pendingPin.x;
    editingBinding.posY = pendingPin.y;
  }
  editorActiveSlot = 'Single';
  document.getElementById('renameRow').classList.add('hidden');
  document.getElementById('toggleRenameBtn').textContent = '改名';
  document.getElementById('edKeyName').value = editingBinding.keyName || '';
  document.getElementById('delBindingBtn').classList.toggle('hidden', !editingBinding.id);
  document.getElementById('bindingEditor').classList.remove('hidden');
  renderBindingEditorModal();
  if (cur && cur.hasPhoto) renderVisualRemoteCanvas(cur);
}

function toggleRenameInput() {
  const row = document.getElementById('renameRow');
  const btn = document.getElementById('toggleRenameBtn');
  if (!row) return;
  const hidden = row.classList.toggle('hidden');
  if (btn) btn.textContent = hidden ? '改名' : '完成';
  if (!hidden) {
    const inp = document.getElementById('edKeyName');
    if (inp) inp.focus();
  }
}

function onKeyNameInput(val) {
  if (!editingBinding) return;
  editingBinding.keyName = val;
  document.getElementById('bindEditorHeading').textContent = (val || '').trim() || '未命名按键';
}

function switchEditorSlot(slot) {
  editorActiveSlot = slot;
  renderBindingEditorModal();
}

function selectActionInEditor(actionId) {
  if (!editingBinding) return;
  const f = slotFieldName(editorActiveSlot);
  const prev = getEditorSlotSpec(editorActiveSlot);
  const next = {
    action: actionId,
    param: prev.action === actionId ? (prev.param || '') : '',
    paramLabel: prev.action === actionId ? (prev.paramLabel || '') : '',
    sendEnter: actionId === 'hold_point' && editorActiveSlot !== 'Single',
  };
  if (actionId === 'launch_app' && !next.param) {
    const apps = (detail && detail.installedApps) || [];
    if (apps.length > 0) {
      next.param = apps[0].packageName;
      next.paramLabel = apps[0].label;
    }
  } else if ((actionId === 'tap_point' || actionId === 'hold_point') && !next.param) {
    next.param = (actionId === 'hold_point' && editorActiveSlot !== 'Single') ? '0.90,0.50' : '0.50,0.50';
  } else if (actionId === 'key_combo' && !next.param) {
    next.param = 'ctrl+w';
    next.paramLabel = 'Ctrl + W';
  }
  editingBinding[f] = next;
  renderBindingEditorModal();
}

function formatWebKeyComboLabel(raw) {
  const names = {
    ctrl:'Ctrl', rctrl:'右 Ctrl', alt:'Alt', ralt:'右 Alt', shift:'Shift', rshift:'右 Shift',
    meta:'Win', rmeta:'右 Win', esc:'Esc', tab:'Tab', enter:'Enter', space:'Space',
    backspace:'Backspace', delete:'Delete', insert:'Insert', home:'Home', end:'End',
    page_up:'PgUp', page_down:'PgDn', print_screen:'PrtSc', scroll_lock:'ScrLk',
    pause:'Pause', caps_lock:'CapsLock', menu:'Menu',
    num_lock:'NumLk', num_div:'小键盘 /', num_mul:'小键盘 *', num_sub:'小键盘 -',
    num_add:'小键盘 +', num_enter:'小键盘 Enter', num_dec:'小键盘 .',
    up:'↑', down:'↓', left:'←', right:'→'
  };
  const toks = (raw || '').split('+').map(s => s.trim().toLowerCase()).filter(Boolean);
  return toks.map(k => names[k] || (k.startsWith('num_') && k.length === 5 ? ('小键盘 ' + k.slice(4)) : k.toUpperCase())).join(' + ');
}

function setWebKeyComboParam(val) {
  updateActiveSlotParam(val, formatWebKeyComboLabel(val));
}

function toggleWebKeyboardKey(tok) {
  if (!editingBinding || !tok) return;
  const spec = getEditorSlotSpec(editorActiveSlot);
  const modOrder = ['ctrl','alt','shift','meta','rctrl','ralt','rshift','rmeta'];
  const raw = (spec.param || '').split('+').map(s => s.trim().toLowerCase()).filter(Boolean);
  const set = new Set(raw);
  if (set.has(tok)) set.delete(tok); else set.add(tok);
  const mods = modOrder.filter(m => set.has(m));
  const rest = Array.from(set).filter(k => modOrder.indexOf(k) < 0);
  const ordered = mods.concat(rest);
  const joined = ordered.join('+');
  spec.param = joined;
  spec.paramLabel = formatWebKeyComboLabel(joined);
  renderBindingEditorModal();
}

let webKb104Open = false;
function buildWebKeyboard104Html(selectedSet) {
  const rows = [
    [['esc','Esc',0,4,1],['f1','F1',8,4],['f2','F2',12,4],['f3','F3',16,4],['f4','F4',20,4],['f5','F5',26,4,1],['f6','F6',30,4,1],['f7','F7',34,4,1],['f8','F8',38,4,1],['f9','F9',44,4],['f10','F10',48,4],['f11','F11',52,4],['f12','F12',56,4],['print_screen','PrtSc',62,4],['scroll_lock','ScrLk',66,4],['pause','Pause',70,4]],
    [['`','`',0,4],['1','1',4,4],['2','2',8,4],['3','3',12,4],['4','4',16,4],['5','5',20,4],['6','6',24,4],['7','7',28,4],['8','8',32,4],['9','9',36,4],['0','0',40,4],['-','-',44,4],['=','=',48,4],['backspace','⌫ Back',52,8,1],['insert','Ins',62,4],['home','Home',66,4],['page_up','PgUp',70,4],['num_lock','Num',76,4,1],['num_div','/',80,4,1],['num_mul','*',84,4,1],['num_sub','-',88,4,1]],
    [['tab','Tab',0,6,1],['q','Q',6,4],['w','W',10,4],['e','E',14,4],['r','R',18,4],['t','T',22,4],['y','Y',26,4],['u','U',30,4],['i','I',34,4],['o','O',38,4],['p','P',42,4],['[','[',46,4],[']',']',50,4],['\\','\\',54,6],['delete','Del',62,4],['end','End',66,4],['page_down','PgDn',70,4],['num_7','7',76,4],['num_8','8',80,4],['num_9','9',84,4],['num_add','+',88,4,1,2]],
    [['caps_lock','Caps',0,7,1],['a','A',7,4],['s','S',11,4],['d','D',15,4],['f','F',19,4],['g','G',23,4],['h','H',27,4],['j','J',31,4],['k','K',35,4],['l','L',39,4],[';',';',43,4],["'","'",47,4],['enter','↩ Enter',51,9,1],['num_4','4',76,4],['num_5','5',80,4],['num_6','6',84,4]],
    [['shift','Shift',0,9,1],['z','Z',9,4],['x','X',13,4],['c','C',17,4],['v','V',21,4],['b','B',25,4],['n','N',29,4],['m','M',33,4],[',',',',37,4],['.','.',41,4],['/','/',45,4],['rshift','Shift',49,11,1],['up','↑',66,4,1],['num_1','1',76,4],['num_2','2',80,4],['num_3','3',84,4],['num_enter','Enter',88,4,1,2]],
    [['ctrl','Ctrl',0,5,1],['meta','Win',5,5,1],['alt','Alt',10,5,1],['space','Space',15,25],['ralt','Alt',40,5,1],['rmeta','Win',45,5,1],['menu','Menu',50,5,1],['rctrl','Ctrl',55,5,1],['left','←',62,4,1],['down','↓',66,4,1],['right','→',70,4,1],['num_0','0',76,8],['num_dec','.',84,4]]
  ];
  let cells = '';
  rows.forEach((r, ri) => {
    const gridRow = ri === 0 ? 1 : ri + 2;
    r.forEach(k => {
      const [tok, lbl, col, span, acc, rspan] = k;
      const sel = selectedSet.has(tok);
      const style = 'grid-column:' + (col + 1) + '/span ' + span + ';grid-row:' + gridRow + (rspan ? '/span ' + rspan : '') + ';height:100%;margin:0 1.5px;border-radius:6px;border:1px solid ' + (sel ? '#0062cc' : '#cbd5e1') + ';background:' + (sel ? '#0a84ff' : (acc ? '#e2e8f0' : '#fff')) + ';color:' + (sel ? '#fff' : '#0f172a') + ';font-size:11px;font-weight:600;cursor:pointer;padding:0 2px;';
      cells += '<button type="button" style="' + style + '" data-key="' + esc(tok) + '" onclick="toggleWebKeyboardKey(this.dataset.key)">' + esc(lbl) + '</button>';
    });
  });
  return '<div style="overflow-x:auto;background:#f1f5f9;border-radius:10px;padding:8px;margin:8px 0;">' +
    '<div style="display:grid;grid-template-columns:repeat(92,9px);grid-template-rows:32px 6px repeat(5,32px);row-gap:3px;width:828px;">' + cells + '</div>' +
    '</div>';
}

function updateActiveSlotParam(val, label) {
  if (!editingBinding) return;
  const spec = getEditorSlotSpec(editorActiveSlot);
  spec.param = val;
  if (label !== undefined) spec.paramLabel = label;
  renderEditorFooterSummary();
}

function onLaunchAppParamChange(sel) {
  const opt = sel && sel.selectedOptions && sel.selectedOptions[0];
  updateActiveSlotParam(sel ? sel.value : '', opt ? opt.textContent : '');
}

function renderEditorFooterSummary() {
  const el = document.getElementById('editorAssignSummary');
  if (!el || !editingBinding) return;
  const parts = [];
  const s1 = specPreviewText(editingBinding.single);
  const s2 = specPreviewText(editingBinding.doubleTap);
  const s3 = specPreviewText(editingBinding.longPress);
  if (s1) parts.push('单击：' + s1);
  if (s2) parts.push('双击：' + s2);
  if (s3) parts.push('长按：' + s3);
  el.textContent = parts.length ? parts.join(' ｜ ') : '当前仅拦截原键（点上方分组里的动作即可设置）';
}

function renderBindingEditorModal() {
  if (!editingBinding) return;
  const title = (editingBinding.keyName || '').trim() || '未命名按键';
  document.getElementById('bindEditorHeading').textContent = title;
  const codeHint = editingBinding.scanCode > 0 ? ('扫描码 ' + editingBinding.scanCode + ' · ' + (editingBinding.trigger || '')) : (editingBinding.trigger || '未绑定硬件键');
  document.getElementById('bindEditorSub').textContent = (editingBinding.id ? '全局默认 · ' : '新录按键 · ') + codeHint;

  // Update 单击 / 双击 / 长按 tabs with blue active dots
  [['Single','单击'], ['Double','双击'], ['Long','长按']].forEach(([slot, lbl]) => {
    const tab = document.getElementById('slotTab' + slot);
    if (!tab) return;
    const spec = getEditorSlotSpec(slot);
    const hasAct = spec.action && spec.action !== 'none';
    tab.className = 'slot-tab' + (editorActiveSlot === slot ? ' active' : '');
    tab.innerHTML = esc(lbl) + (hasAct ? '<span class="slot-dot"></span>' : '');
  });

  // Render parameter box if the active action requires one
  const curSpec = getEditorSlotSpec(editorActiveSlot);
  const paramCard = document.getElementById('activeSlotParamCard');
  if (curSpec.action === 'launch_app') {
    const apps = (detail && detail.installedApps) || [];
    paramCard.classList.remove('hidden');
    paramCard.innerHTML = '<div class="field-label" style="color:var(--blue);">选择要打开的电视 / 手机应用</div>' +
      '<select style="width:100%;" onchange="onLaunchAppParamChange(this)">' +
      (apps.length ? apps.map(a => '<option value="' + esc(a.packageName) + '"' + (a.packageName === curSpec.param ? ' selected' : '') + '>' + esc(a.label) + '</option>').join('') : '<option value="">未读取到应用列表</option>') +
      '</select>';
  } else if (curSpec.action === 'type_text') {
    paramCard.classList.remove('hidden');
    paramCard.innerHTML = '<div class="field-label" style="color:var(--blue);">要输入的固定文字</div>' +
      '<input type="text" style="width:100%;" value="' + esc(curSpec.param || '') + '" placeholder="输入要发送的文字内容" oninput="updateActiveSlotParam(this.value)" />';
  } else if (curSpec.action === 'key_combo') {
    paramCard.classList.remove('hidden');
    const presets = [['ctrl+w','Ctrl+W（三星DeX）'],['ctrl+c','Ctrl+C 复制'],['ctrl+v','Ctrl+V 粘贴'],['ctrl+x','Ctrl+X 剪切'],['ctrl+a','Ctrl+A 全选'],['ctrl+z','Ctrl+Z 撤销'],['alt+tab','Alt+Tab 切窗'],['meta+d','Win+D 桌面']];
    const selSet = new Set((curSpec.param || '').split('+').map(s => s.trim().toLowerCase()).filter(Boolean));
    const prettyCombo = formatWebKeyComboLabel(curSpec.param || '');
    paramCard.innerHTML = '<div class="field-label" style="color:var(--blue);display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">' +
      '<span>键盘快捷键（系统级快捷键支持 Shizuku 免 Root 授权或 Root 增强模式）</span>' +
      '<span style="display:flex;gap:6px;align-items:center;">' +
      (selSet.size ? '<button type="button" class="act-pill" onclick="setWebKeyComboParam(\'\');renderBindingEditorModal();">清空</button>' : '') +
      '<button type="button" class="act-pill' + (webKb104Open ? ' selected' : '') + '" onclick="webKb104Open=!webKb104Open;renderBindingEditorModal();">' + (webKb104Open ? '收起 104 键全键盘' : '展开 104 键全键盘自选') + '</button>' +
      '</span></div>' +
      (prettyCombo ? '<div style="font-size:12px;font-weight:700;color:var(--blue);margin:2px 0 6px;">当前组合：' + esc(prettyCombo) + '</div>' : '') +
      (webKb104Open ? buildWebKeyboard104Html(selSet) : '') +
      '<div style="display:flex;flex-wrap:wrap;gap:6px;margin-bottom:8px;">' +
      presets.map(p => '<button type="button" class="act-pill' + ((curSpec.param||'').toLowerCase() === p[0] ? ' selected' : '') + '" onclick="setWebKeyComboParam(\'' + p[0] + '\');renderBindingEditorModal();">' + esc(p[1]) + '</button>').join('') +
      '</div>' +
      '<input type="text" style="width:100%;" value="' + esc(curSpec.param || '') + '" placeholder="例如：ctrl+w、ctrl+shift+esc、f5" oninput="setWebKeyComboParam(this.value)" />';
  } else if (curSpec.action === 'open_url') {
    paramCard.classList.remove('hidden');
    paramCard.innerHTML = '<div class="field-label" style="color:var(--blue);">要打开的网页链接</div>' +
      '<input type="text" style="width:100%;" value="' + esc(curSpec.param || '') + '" placeholder="https://..." oninput="updateActiveSlotParam(this.value)" />';
  } else if (curSpec.action === 'tap_point' || curSpec.action === 'hold_point') {
    paramCard.classList.remove('hidden');
    paramCard.innerHTML = '<div class="field-label" style="color:var(--blue);">屏幕归一化坐标（x,y，如 0.90,0.50 表示右边缘倍速区）</div>' +
      '<input type="text" style="width:100%;" value="' + esc(curSpec.param || '') + '" placeholder="0.50,0.50" oninput="updateActiveSlotParam(this.value)" />';
  } else {
    paramCard.classList.add('hidden');
    paramCard.innerHTML = '';
  }

  // Render categorized action groups matching Android App's exact group order!
  const catalog = (detail && detail.actionsCatalog) || [];
  const groupOrder = ['刷屏与触控', '系统控制', '媒体控制', '应用与文件', '进阶动作', '其他'];
  const grouped = {};
  catalog.forEach(a => {
    const g = a.group || '其他';
    (grouped[g] = grouped[g] || []).push(a);
  });
  const orderedGroups = groupOrder.filter(g => grouped[g] && grouped[g].length)
    .concat(Object.keys(grouped).filter(g => groupOrder.indexOf(g) < 0));

  const pickerEl = document.getElementById('groupedActionPicker');
  pickerEl.innerHTML = orderedGroups.map(g => {
    const pills = grouped[g].map(a => {
      const sel = curSpec.action === a.id;
      return '<button type="button" class="act-pill' + (sel ? ' selected' : '') + '" onclick="selectActionInEditor(\'' + esc(a.id) + '\')">' + esc(a.label) + '</button>';
    }).join('');
    return '<div class="act-group">' +
      '<div class="act-group-title"><span>' + esc(g) + '</span><span>' + grouped[g].length + ' 项</span></div>' +
      '<div class="act-grid">' + pills + '</div>' +
    '</div>';
  }).join('');

  renderEditorFooterSummary();
}

function onBindingBackdropClick(ev) {
  if (ev.target && ev.target.id === 'bindingEditor') closeBindingEditor();
}

function closeBindingEditor() {
  editingBinding = null;
  webKb104Open = false;
  document.getElementById('bindingEditor').classList.add('hidden');
  const cur = currentRemote();
  if (cur && cur.hasPhoto) renderVisualRemoteCanvas(cur);
}

async function saveCurrentBinding() {
  const cur = currentRemote();
  if (!cur || !editingBinding) return;
  const savedName = (document.getElementById('edKeyName').value || '').trim() || editingBinding.keyName || '未命名按键';
  const savedKeyCode = editingBinding.keyCode || 0;
  editingBinding.keyName = savedName;
  const s1 = getEditorSlotSpec('Single');
  const s2 = getEditorSlotSpec('Double');
  const s3 = getEditorSlotSpec('Long');
  const hasAction = (s1.action && s1.action !== 'none') || (s2.action && s2.action !== 'none') || (s3.action && s3.action !== 'none');
  try {
    await apiFetch('/api/bindings/save', {
      method: 'POST', headers: {'Content-Type':'application/json'},
      body: JSON.stringify({ remoteId: cur.id, binding: editingBinding })
    });
    pendingPin = null;
    closeBindingEditor();
    await connectAll();
    const isNavKey = TV_NAV_KEYCODES.indexOf(savedKeyCode) >= 0;
    const navTip = (isNavKey && hasAction)
      ? '（提示：方向/确定/返回键在 10RemoteHub 自己界面内会防锁死自动放行，切出到电视桌面或其他 App 里立刻生效）'
      : '';
    showMsg('按键「' + savedName + '」已保存并立即生效！' + navTip, false);
  } catch (e) { showMsg(e.message, true); }
}

async function deleteCurrentBinding() {
  const cur = currentRemote();
  if (!cur || !editingBinding || !editingBinding.id) return;
  try {
    await apiFetch('/api/bindings/delete', {
      method: 'POST', headers: {'Content-Type':'application/json'},
      body: JSON.stringify({ remoteId: cur.id, bindingId: editingBinding.id })
    });
    closeBindingEditor();
    await connectAll();
    showMsg('已删除按键。', false);
  } catch (e) { showMsg(e.message, true); }
}

async function toggleLayerPassthrough(layerId) {
  const cur = currentRemote();
  if (!cur) return;
  const layer = (cur.appLayers || []).find(l => l.id === layerId);
  if (!layer) return;
  const nextPt = !layer.passthrough;
  try {
    await apiFetch('/api/layers/save', {
      method: 'POST', headers: {'Content-Type':'application/json'},
      body: JSON.stringify({
        remoteId: cur.id,
        packageName: layer.packageName,
        appName: layer.appName || layer.packageName,
        enabled: layer.enabled !== false,
        passthrough: nextPt
      })
    });
    await connectAll();
    showMsg(nextPt
      ? ('已设为在「' + (layer.appName || layer.packageName) + '」暂停改键（原键直通）。')
      : ('已恢复在「' + (layer.appName || layer.packageName) + '」启用自定义改键。'), false);
  } catch (e) { showMsg(e.message, true); }
}

function prepareCopyAppLayer(layerId) {
  const cur = currentRemote();
  const copySel = document.getElementById('newLayerCopyFromSelect');
  const appSel = document.getElementById('newLayerAppSelect');
  if (!cur || !copySel) return;
  const src = (cur.appLayers || []).find(l => l.id === layerId);
  if (!src) return;
  copySel.classList.remove('hidden');
  copySel.value = layerId;
  if (appSel) {
    appSel.focus();
  }
  showMsg('已选定复制源「' + (src.appName || src.packageName) + '」，请在上方选择目标应用后点「＋ 添加应用层」。', false);
}

async function addAppLayer() {
  const cur = currentRemote();
  const sel = document.getElementById('newLayerAppSelect');
  const copySel = document.getElementById('newLayerCopyFromSelect');
  if (!cur || !sel.value) return;
  const pkg = sel.value;
  const appName = (sel.selectedOptions && sel.selectedOptions[0] && sel.selectedOptions[0].textContent.split(' (')[0]) || pkg;
  const copyFromLayerId = (copySel && copySel.value) ? copySel.value : '';
  let overwrite = false;
  if (copyFromLayerId) {
    const existing = (cur.appLayers || []).find(l => l.packageName === pkg);
    if (existing && existing.id === copyFromLayerId) {
      showMsg('目标应用和复制源是同一个应用，请换一个目标应用。', true);
      return;
    }
    if (existing) {
      if (!window.confirm('「' + appName + '」已有应用层，确定用选定应用层的按键设置覆盖它吗？')) {
        return;
      }
      overwrite = true;
    }
  }
  try {
    await apiFetch('/api/layers/save', {
      method: 'POST', headers: {'Content-Type':'application/json'},
      body: JSON.stringify({ remoteId: cur.id, packageName: pkg, appName, enabled: true, copyFromLayerId, overwrite })
    });
    if (copySel) copySel.value = '';
    await connectAll();
    showMsg(copyFromLayerId ? ('已将按键设置复制到应用层「' + appName + '」。') : ('已添加应用专属层「' + appName + '」。'), false);
  } catch (e) { showMsg(e.message, true); }
}

async function deleteLayer(layerId) {
  const cur = currentRemote();
  if (!cur) return;
  const target = (cur.appLayers || []).find(l => l.id === layerId);
  const name = target ? (target.appName || target.packageName || '该应用') : '该应用';
  const count = target && target.overrides ? Object.keys(target.overrides).length : 0;
  const detail = target && target.passthrough
    ? '（当前已设为暂停改键）'
    : (count > 0 ? ('（含 ' + count + ' 个定制键）') : '');
  if (!window.confirm('确定删除「' + name + '」的应用专属层' + detail + '吗？全局默认按键不受影响，此操作无法撤销。')) {
    return;
  }
  try {
    await apiFetch('/api/layers/delete', {
      method: 'POST', headers: {'Content-Type':'application/json'},
      body: JSON.stringify({ remoteId: cur.id, layerId })
    });
    await connectAll();
    showMsg('已删除应用专属层「' + name + '」。', false);
  } catch (e) { showMsg(e.message, true); }
}

// ============ TAB 2: ANDROID/TV MINI-PROGRAM PANELS ============
function renderPanels() {
  const actSel = document.getElementById('panelActionSelect');
  actSel.innerHTML = ANDROID_PANEL_ACTIONS.map(a => '<option value="' + esc(a.id) + '">' + esc(a.label) + '</option>').join('');
  const apps = (detail && detail.installedApps) || [];
  document.getElementById('panelAppSelect').innerHTML = apps.map(a => '<option value="' + esc(a.packageName) + '">' + esc(a.label) + '</option>').join('') || '<option value="">无可用应用</option>';

  const list = panelBundle.custom_modes || [];
  const listEl = document.getElementById('panelModeList');
  if (list.length === 0) {
    listEl.innerHTML = '<div class="hint">还没有自定义小程序面板，点上方按钮新建一套安卓/电视专用遥控面板即可。</div>';
  } else {
    listEl.innerHTML = list.map(m =>
      '<div class="item' + (m.key === activePanelKey ? ' active' : '') + '">' +
        '<div style="flex:1; cursor:pointer;" onclick="selectPanel(\'' + esc(m.key) + '\')">' +
          '<div class="item-title">' + esc(m.name || m.key) + '</div>' +
          '<div class="item-sub">' + ((m.components && m.components.length) || 0) + ' 个控件块</div>' +
        '</div>' +
        '<button class="ghost" onclick="selectPanel(\'' + esc(m.key) + '\')">编辑</button>' +
      '</div>'
    ).join('');
  }

  const active = list.find(m => m.key === activePanelKey) || null;
  const ed = document.getElementById('panelEditorCard');
  if (!active) { ed.classList.add('hidden'); return; }
  ed.classList.remove('hidden');
  document.getElementById('panelNameInput').value = active.name || '';
  const blocksEl = document.getElementById('panelBlocksList');
  const comps = active.components || [];
  if (comps.length === 0) {
    blocksEl.innerHTML = '<div class="hint">面板还是空的，从上方点选控件或按钮加进来吧。</div>';
  } else {
    blocksEl.innerHTML = comps.map((c, idx) =>
      '<div class="item"><div><div class="item-title">' + esc(describePanelBlock(c)) + '</div>' +
      '<div class="item-sub">类型：' + esc(c.type) + '</div></div>' +
      '<div class="row">' +
        (idx > 0 ? '<button class="sec" style="padding:5px 9px; font-size:12px;" onclick="movePanelBlock(' + idx + ',-1)">↑</button>' : '') +
        (idx < comps.length - 1 ? '<button class="sec" style="padding:5px 9px; font-size:12px;" onclick="movePanelBlock(' + idx + ',1)">↓</button>' : '') +
        '<button class="danger" style="padding:5px 9px; font-size:12px;" onclick="removePanelBlock(' + idx + ')">删</button>' +
      '</div></div>'
    ).join('');
  }
}

function describePanelBlock(c) {
  if (c.type === 'touchpad') return '触控板（移动光标 / 点按 / 滑屏）';
  if (c.type === 'airmouse') return '体感飞鼠感应区';
  if (c.type === 'sendtext') return '手机打字上屏输入框';
  if (Array.isArray(c.items) && c.items.length > 0) {
    return '按键行：' + c.items.map(it => it.label || (it.send && (it.send.target || it.send.value)) || '键').join(' · ');
  }
  return c.type;
}

function reflowPanelLayouts(comps) {
  let y = 0;
  comps.forEach((c, i) => {
    const h = (c.type === 'touchpad' || c.type === 'airmouse') ? 3 : 1;
    c.id = c.id || ('c' + i + '_' + c.type);
    c.layout = { x: 0, y: y, w: 6, h: h };
    y += h;
  });
}

function createPanelFromTemplate(kind) {
  const used = new Set((panelBundle.custom_modes || []).map(m => m.key));
  let n = 1;
  while (used.has('custom_' + n)) n++;
  const key = 'custom_' + n;
  const comps = kind === 'tv' ? [
    { id: 'c0_dpad', type: 'keyrow', items: [
      { label: '←', send: { kind: 'key', value: 'left' } },
      { label: '↑', send: { kind: 'key', value: 'up' } },
      { label: '确定', primary: true, send: { kind: 'key', value: 'enter' } },
      { label: '↓', send: { kind: 'key', value: 'down' } },
      { label: '→', send: { kind: 'key', value: 'right' } },
    ] },
    { id: 'c1_sys', type: 'keyrow', items: [
      { label: '返回', send: { kind: 'common', target: 'back' } },
      { label: '桌面', send: { kind: 'common', target: 'home' } },
      { label: '多任务', send: { kind: 'common', target: 'recents' } },
      { label: '鼠标', send: { kind: 'common', target: 'cursor_toggle' } },
    ] },
    { id: 'c2_swipe', type: 'keyrow', items: [
      { label: '上一条', send: { kind: 'common', target: 'scroll_up' } },
      { label: '播停', send: { kind: 'common', target: 'play_pause' } },
      { label: '下一条', primary: true, send: { kind: 'common', target: 'scroll_down' } },
    ] },
    { id: 'c3_vol', type: 'keyrow', items: [
      { label: '音量 −', send: { kind: 'common', target: 'volume_down' } },
      { label: '静音', send: { kind: 'common', target: 'mute' } },
      { label: '音量 +', send: { kind: 'common', target: 'volume_up' } },
    ] },
    { id: 'c4_text', type: 'sendtext' },
  ] : [];
  reflowPanelLayouts(comps);
  panelBundle.custom_modes.push({
    key,
    name: kind === 'tv' ? '安卓 / 电视遥控' : ('自定义面板 ' + n),
    custom: true,
    orient: 'portrait',
    components: comps
  });
  activePanelKey = key;
  renderPanels();
}

function selectPanel(key) { activePanelKey = key; renderPanels(); }
function activePanel() { return (panelBundle.custom_modes || []).find(m => m.key === activePanelKey) || null; }
function onPanelNameChange(v) { const p = activePanel(); if (p) p.name = v; }

function addPanelBlock(kind) {
  const p = activePanel();
  if (!p) return;
  if (kind === 'touchpad') p.components.push({ type: 'touchpad' });
  else if (kind === 'airmouse') p.components.push({ type: 'airmouse' });
  else if (kind === 'sendtext') p.components.push({ type: 'sendtext' });
  else if (kind === 'dpad') p.components.push({ type: 'keyrow', items: [
    { label: '←', send: { kind: 'key', value: 'left' } },
    { label: '↑', send: { kind: 'key', value: 'up' } },
    { label: '确定', primary: true, send: { kind: 'key', value: 'enter' } },
    { label: '↓', send: { kind: 'key', value: 'down' } },
    { label: '→', send: { kind: 'key', value: 'right' } },
  ] });
  else if (kind === 'volume') p.components.push({ type: 'keyrow', items: [
    { label: '音量 −', send: { kind: 'common', target: 'volume_down' } },
    { label: '静音', send: { kind: 'common', target: 'mute' } },
    { label: '音量 +', send: { kind: 'common', target: 'volume_up' } },
  ] });
  reflowPanelLayouts(p.components);
  renderPanels();
}

function addPanelActionButton() {
  const p = activePanel();
  const id = document.getElementById('panelActionSelect').value;
  const meta = ANDROID_PANEL_ACTIONS.find(a => a.id === id);
  if (!p || !meta) return;
  const last = p.components[p.components.length - 1];
  const btn = { label: meta.label, send: { kind: 'common', target: meta.id } };
  if (last && last.type === 'buttons' && Array.isArray(last.items) && last.items.length < 3) {
    last.items.push(btn);
  } else {
    p.components.push({ type: 'buttons', items: [btn] });
  }
  reflowPanelLayouts(p.components);
  renderPanels();
}

function addPanelAppButton() {
  const p = activePanel();
  const sel = document.getElementById('panelAppSelect');
  if (!p || !sel.value) return;
  const label = (sel.selectedOptions && sel.selectedOptions[0] && sel.selectedOptions[0].textContent) || sel.value;
  const btn = { label: '打开 ' + label, send: { kind: 'toggle_app', target: sel.value } };
  const last = p.components[p.components.length - 1];
  if (last && last.type === 'buttons' && Array.isArray(last.items) && last.items.length < 3) {
    last.items.push(btn);
  } else {
    p.components.push({ type: 'buttons', items: [btn] });
  }
  reflowPanelLayouts(p.components);
  renderPanels();
}

function movePanelBlock(idx, delta) {
  const p = activePanel();
  if (!p) return;
  const to = idx + delta;
  if (to < 0 || to >= p.components.length) return;
  const tmp = p.components[idx];
  p.components[idx] = p.components[to];
  p.components[to] = tmp;
  reflowPanelLayouts(p.components);
  renderPanels();
}

function removePanelBlock(idx) {
  const p = activePanel();
  if (!p) return;
  p.components.splice(idx, 1);
  reflowPanelLayouts(p.components);
  renderPanels();
}

function deleteActivePanel() {
  if (!activePanelKey || !confirm('确定删除这个小程序自定义面板吗？')) return;
  panelBundle.custom_modes = (panelBundle.custom_modes || []).filter(m => m.key !== activePanelKey);
  activePanelKey = (panelBundle.custom_modes[0] && panelBundle.custom_modes[0].key) || null;
  renderPanels();
}

async function savePanelModes() {
  try {
    (panelBundle.custom_modes || []).forEach(m => reflowPanelLayouts(m.components || []));
    const res = await apiFetch('/api/panel-modes', {
      method: 'POST', headers: {'Content-Type':'application/json'},
      body: JSON.stringify(panelBundle)
    });
    showMsg(res.message || '小程序面板已保存并同步！', false);
  } catch (e) { showMsg(e.message, true); }
}

function exportPanelModesFile() {
  const blob = new Blob([JSON.stringify(panelBundle, null, 2)], { type: 'application/json' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = '10remotehub-miniprogram-panels.json';
  document.body.appendChild(a);
  a.click();
  a.remove();
}

function importPanelModesFile(input) {
  const f = input.files && input.files[0];
  if (!f) return;
  f.text().then(async txt => {
    try {
      const obj = JSON.parse(txt);
      if (!Array.isArray(obj.custom_modes)) throw new Error('文件里没有 custom_modes 面板列表');
      panelBundle.custom_modes = obj.custom_modes;
      panelBundle.mode_overlays = obj.mode_overlays || {};
      activePanelKey = (panelBundle.custom_modes[0] && panelBundle.custom_modes[0].key) || null;
      await savePanelModes();
      renderPanels();
    } catch (e) { showMsg('导入失败：' + e.message, true); }
    input.value = '';
  });
}

// ============ TAB 3: BACKUP ============
async function downloadBackup() {
  const t = token();
  if (!t) { showMsg('请先填写配对码', true); return; }
  try {
    const res = await fetch('/api/backup?token=' + encodeURIComponent(t));
    if (!res.ok) throw new Error('导出失败 (HTTP ' + res.status + ')');
    const blob = await res.blob();
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = '10remotehub-android-backup.json';
    document.body.appendChild(a);
    a.click();
    a.remove();
    showMsg('配置备份已开始下载。', false);
  } catch (e) { showMsg(e.message, true); }
}

async function uploadBackup() {
  const fileEl = document.getElementById('fileInput');
  const file = fileEl.files && fileEl.files[0];
  if (!file) { showMsg('请先选择 .json 备份文件', true); return; }
  const mode = document.getElementById('modeSelect').value || 'merge';
  const btn = document.getElementById('uploadBtn');
  btn.disabled = true;
  try {
    const res = await apiFetch('/api/backup?mode=' + encodeURIComponent(mode), {
      method: 'POST', headers: {'Content-Type':'application/json; charset=utf-8'},
      body: await file.text()
    });
    fileEl.value = '';
    showMsg(res.message || '配置导入成功！', false);
    await connectAll();
  } catch (e) { showMsg(e.message, true); }
  finally { btn.disabled = false; }
}

(function init() {
  const params = new URLSearchParams(location.search);
  const t = params.get('token');
  if (t) {
    document.getElementById('tokenInput').value = t;
    connectAll();
  } else {
    updateCliHint();
  }
})();
</script>
</body>
</html>
"""
}

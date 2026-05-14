<div align="center">

[English](#english) | **中文**

</div>

---

# Break Reminder 😺

> 一只会在你工作时突然蹦出来催你休息的小猫——不过是你的男/女朋友版本。

## 功能

- **定时弹出** — 工作一段时间后全屏覆盖，强制你休息
- **自定义素材** — 用你自己的照片/视频替换默认占位符，支持文件夹轮播
- **双重解锁** — 密码解锁 + 倒计时自动解除，两种方式同时生效
- **可爱UI** — 猫咪风格粉色主题，漂浮爪印，猫耳气泡
- **系统托盘** — 安静驻留右下角，右键管理所有设置
- **开机自启** — Settings 里一键开关
- **多图轮播** — 每隔 N 秒自动切换照片，每次打开随机起始

## 安装

下载 [最新 Release](../../releases) 中的 `Break Reminder_*_x64-setup.exe`，双击安装。

首次启动会自动在安装目录创建 `media` 文件夹，把你的图片/视频放进去即可。

## 使用

| 操作 | 方法 |
|------|------|
| 打开设置 | 右键托盘图标 → Settings |
| 修改间隔 | 右键 → Interval → 选择时间 |
| 测试效果 | 右键 → Test Overlay (10s) |
| 暂停/恢复 | 右键 → Pause / Resume |
| 解锁密码 | 默认 `011014`，可在代码中修改 |

## 格式支持

图片: `png` `jpg` `jpeg` `gif` `webp` `bmp`
视频: `webm` `mp4`

## 开发

```bash
# 安装依赖
npm install

# 开发模式
npx tauri dev

# 构建
npx tauri build
```

技术栈: **Tauri v2** (Rust + Web前端) + **Vite**

## 目录结构

```
break-reminder/
├── src/                  # 前端 (HTML/CSS/JS)
│   ├── overlay.html      # 全屏覆盖页
│   ├── index.html        # 设置页
│   ├── scripts/          # JS 逻辑
│   └── styles/           # CSS 样式
├── src-tauri/            # Rust 后端
│   ├── src/
│   │   ├── lib.rs        # Tauri commands
│   │   ├── main.rs       # 入口
│   │   ├── timer.rs      # 计时器
│   │   ├── tray.rs       # 系统托盘
│   │   ├── overlay.rs    # 覆盖窗口
│   │   └── config.rs     # 配置持久化
│   └── Cargo.toml
└── media/                # 👈 放你的照片在这里
```

---

<div align="center">

[English](#english) | **中文**

</div>

---

# English

## Break Reminder 😺

> A cat that pops up to force you to take a break — except it's your girlfriend/boyfriend.

## Features

- **Timed popup** — Fullscreen overlay after your work interval expires
- **Custom media** — Use your own photos/videos, auto-cycling from a folder
- **Dual unlock** — Password + countdown, both active simultaneously
- **Cute UI** — Cat-themed pink design, floating paws, cat-ear bubbles
- **System tray** — Lives quietly in the notification area
- **Auto-start** — Toggle in Settings
- **Slideshow** — Cycles images every N seconds, random start each time

## Install

Download `Break Reminder_*_x64-setup.exe` from the [latest Release](../../releases) and run it.

A `media` folder will be created automatically next to the exe on first launch. Drop your images/videos there.

## Usage

| Action | How |
|--------|-----|
| Settings | Right-click tray → Settings |
| Change interval | Right-click → Interval |
| Test | Right-click → Test Overlay (10s) |
| Pause/Resume | Right-click → Pause / Resume |
| Password | Default `011014` |

## Dev

```bash
npm install
npx tauri dev    # development
npx tauri build  # production build
```

Stack: **Tauri v2** (Rust + Web) + **Vite**

## License

Made with 💖 for someone special.

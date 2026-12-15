export interface SettingsPage {
  id: string;
  title: string;
  symbol: string;
  keywords: string;
}

const page = (id: string, title: string, symbol: string, keywords = ""): SettingsPage => ({ id, title, symbol, keywords });

export const SETTINGS_PAGES: SettingsPage[] = [
  page("network", "Network", "network-wireless", "wifi, wireless, ethernet, wired, vpn, internet, airplane, proxy, dns, ip address, hardware address, metered"),
  page("bluetooth", "Bluetooth", "bluetooth-active", "devices, pair, headphones, speaker, visible, discoverable"),
  page("post", "Post", "post", "send files, share, nearby, phone, localsend, airdrop, receive, transfer, visible"),
  page("display", "Displays", "video-display", "monitor, screen, resolution, scale, refresh rate, night light, arrangement, brightness"),
  page("sound", "Sound", "audio-speakers", "audio, volume, speakers, microphone, output, input, alerts"),
  page("power", "Power and battery", "battery-full-charging", "battery, sleep, suspend, power mode, screen blank, lid, charge limit"),
  page("input", "Input", "input-keyboard", "keyboard, mouse"),
  page("pen", "Pen", "input-tablet", "stylus, drawing tablet, graphics tablet, wacom, palm rejection, handedness, left-handed, pressure, eraser, pen buttons, side buttons"),
  page("printers", "Printers", "printer", "printer, print, printing, test page, ink, toner, paper, airprint, scanner, print queue, cups"),
  page(
    "appearance",
    "Appearance",
    "preferences-desktop-appearance",
    "wallpaper, background, dark, light, style, accent, app icons, tinted, cursor, pointer, mouse pointer, cursor size, text size, animations, fonts, typefaces, install fonts, cursors",
  ),
  page("windows", "App windows", "focus-windows", "see-through windows, see-through, transparent windows, translucent, transparency, blur behind windows, arrange windows, tiling"),
  page("extensions", "Extensions", "application-x-addon", "extensions, add-ons, plugins, rain, desktop effects"),
  page(
    "accessibility",
    "Accessibility",
    "preferences-desktop-accessibility",
    "a11y, universal access, screen reader, orca, zoom, magnifier, large text, high contrast, contrast, reduce animations, reduce motion, cursor size, on-screen keyboard, screen keyboard, sticky keys, slow keys, bounce keys, mouse keys, dwell click, hover click, right-click, locate pointer, find pointer, visual alerts, flash, hearing, vision",
  ),
  page("privacy", "Privacy", "preferences-system-privacy", "screen lock, lock screen notifications, notification content, location, camera, microphone, recent files, file history, trash, temporary files"),
  page(
    "security",
    "Security",
    "security-high",
    "secure boot, tpm, encryption, disk encryption, drive encryption, bitlocker, luks, recovery key, check recovery key, pin, firmware, hardware security, signing key, usb, passwords, keyring, ssh, remote login, developer tools, peek",
  ),
  page("apps", "Apps", "view-app-grid", "default apps, browser, startup, autostart, permissions, location, camera, clipboard, full access, sandbox, saved passwords"),
  page("accounts", "Accounts", "system-users", "users, online accounts, cloud, icloud, icloud drive, apple, onedrive, microsoft, dropbox, nextcloud, webdav, sync, files on demand, sign in"),
  page("language", "Language and time", "preferences-desktop-locale", "region, date and time"),
  page(
    "system",
    "System",
    "software-update-available",
    "updates, about, device name, system, hardware, memory, processor, graphics, storage, organization, join, managed, company, school",
  ),
  page("network/wifi", "Wi‑Fi", "network-wireless"),
  page("network/ethernet", "Ethernet", "network-wired"),
  page("network/vpn", "VPN", "network-vpn"),
  page("network/firewall", "Firewall", "security-high", "firewall, ports, open port, home network, public network, incoming connections, network type"),
  page("network/proxy", "Proxy", "preferences-system-network-proxy"),
  page("sound/custom", "Your own sounds", "audio-x-generic", "system sounds, custom sounds, sound theme, sound set, notification sound, alert sound, ringtone"),
  page("input/shortcuts", "Keyboard shortcuts", "preferences-desktop-keyboard-shortcuts"),
  page("input/dictation", "Dictation", "audio-input-microphone", "speech, voice typing, speech to text, talk, microphone, parakeet, whisper, speech models, super alt"),
  page("appearance/wallpaper", "Wallpaper", "preferences-desktop-wallpaper", "background, picture, photo, video wallpaper, live wallpaper, rain, desktop background"),
  page("appearance/colors", "Colors", "preferences-color", "dark mode, light mode, dark style, light style, night, accent color, highlight color, pure black, oled, schedule, corners"),
  page(
    "appearance/taskbar",
    "Taskbar",
    "user-desktop",
    "panel, dock, auto-hide, hide automatically, hide taskbar, floating, transparent, pinned apps, alignment, layout, islands, edit taskbar, move taskbar, start button, start menu, displays, workspace, desktop, virtual desktop",
  ),
  page("appearance/themes", "Themes", "preferences-desktop-appearance", "theme, look, save theme, import theme, export theme, share theme, theme from wallpaper"),
  page("appearance/lock", "Lock screen", "system-lock-screen"),
  page(
    "privacy/sharing",
    "Screen and input sharing",
    "video-display",
    "screen sharing, screen recording, screencast, remote desktop, remote control, capture, who can see my screen, control my computer, revoke",
  ),
  page("security/encryption", "Device encryption", "drive-harddisk"),
  page("security/keyring", "Passwords and keys", "dialog-password"),
  page("security/remote-login", "Remote login", "utilities-terminal", "ssh, sshd, remote login, remote access, authorized keys, public key, terminal, server, sign in from another device"),
  page("accounts/login", "Login screen", "system-lock-screen", "greeter, sign in, automatic login, autologin, session, wallpaper, users, lock screen, hidden users"),
  page("accounts/add", "Add an account", "list-add", "sign in, online accounts, icloud, onedrive, dropbox, nextcloud, webdav"),
  page(
    "system/update-settings",
    "Update settings",
    "software-update-available",
    "automatic updates, schedule, download in the background, release channel, nightly, stable, firmware, bios, go back, previous version, rollback, nvidia, driver",
  ),
];

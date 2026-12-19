---
name: remoteline-known-issues
description: Use when debugging or planning fixes in RemoteLine, before reporting a bug as new, or when a change touches session start, bitrate, Windows encoders or anything not verified on real hardware.
---

# Known and suspected issues

Remove an entry when it is fixed or disproved. "Suspected": found by reading, write the failing test first.

| Where | What |
|---|---|
| Windows | Not built or run since the fork (only `approval-channel` was type-checked). The web listener runs as SYSTEM |
| `run_session_logic` | Suspected: awaits session set-up and the 1.2 s encoder wait, other messages wait (ends do not) |
| lunaris-media Linux audio | Falls back to the default ALSA input, the microphone: closed by `ALSA_CONFIG_PATH=/dev/null` in `agent::run`. Keep it |
| `media` drm_service/auth.rs | The capture service (root) cannot tell the agent from another program of the same user: `LD_PRELOAD` can be wiped from environ, a socket kept over exec, code injected before. Lets such a program see the screen on Wayland without the portal. Off by default since 0.9.7 |
| lunaris-media `windows_nvenc.rs` | Rewritten against SDK 12.2 (`nvEncodeAPI.h`): structure sizes and offsets asserted at compile time, bit rate set with the preset and changed by `NvEncReconfigureEncoder`, P4 with low-latency tuning. Type-checked for Windows in a scratch crate, never run on an NVIDIA card; needs driver 551 or newer |
| lunaris-media `windows_qsv.rs` | Rewritten from Intel's headers after 0.9.12 (layouts asserted in `qsv_abi.rs`); never run on Intel hardware. Colour description is not written into the stream |
| lunaris-media `WindowsAutoEncoder` | Software fallback (FFmpeg x264) at start and after 3 failed encodes in a row; builds on CI, never run on Windows |
| lunaris-media `windows_nvenc.rs`, `windows_amf.rs`, `windows_qsv.rs` | The video processor's input view (`ManuallyDrop`) is now released by hand after each blit; never run on Windows |
| macOS | Compiles and links on CI (`macos.yml`, by hand, `macos-15-intel`; the arm64 runners often have no free place). Never run on a Mac. Capture is `capture/macos.rs` (ScreenCaptureKit to BGRA in memory, cursor drawn into the picture). Input is `media/src/input_macos.rs` (Quartz events from Windows virtual keys; key table tested here, the rest compiled by CI only; needs the Accessibility permission, only logged when missing; no key by position, no Num Lock). Missing: sound (`audio/macos.rs` refuses), launchd, package, signing, Screen Recording and Accessibility permission prompts, the window (Qt) |
| lunaris-media `FfmpegEncoder` | AMF ignores bitrate changes; VAAPI reopens the encoder at each |
| new stream | Suspected: on a slow machine (GitHub's, x264) it often takes a second more, as if the first DTLS packet came too early and was sent again after 1 s. Not seen with NVENC here (30 of 30) |
| `media_addresses` | More than about ten sessions at once: ports outside 6869-6888 |
| `net.rs` `peer_allowed` | Public IPv6 of the own subnet is refused |
| workflow | vcpkg (opus, OpenSSL) and choco packages are not pinned; FFmpeg and what is in it are, by commit |
| `Access::revoke` | A failed write is reported, but the device is back after a restart |
| page on GitHub | Firefox 158 refuses the connection (not found out why); Safari not tried |
| firewall.rs | Offered until done from the window once, also when the ports are open already |
| manage.rs, NSIS finish page | Never run on a real Windows |
| Adding by the device in control (`pair_ask`, `Admit`, `admit.js`) | Never run with a real second device or in a real browser session; the page flow (`joinByPassword` asking `pair_tailnet` first, then `pair_ask`) has no DOM test. The digits are compared by the person only |
| Adding by the password over Tailscale (`pair_tailnet`) | Linux hosts only (`whois`); the page's step (`joinByPassword`, `join` in app.js) was never run against a real tailnet. A link, which says anything, can lead a browser to another computer that then hears the password: the page says to type it only for a link one made |
| sign-in at one computer by several people | One password for all devices |

Not measured: Wi-Fi and VPN, Wayland, AMD and Intel encoders, hardware decoding in the browser.

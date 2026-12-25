# Batch 1: install the page, take a picture, lock on leaving

Asked for by the user on 2026-12-23 ("làm tất cả chúng đi", then "tiếp tục làm đi").
Android as a controlled device is left out.

## Install the page as an app

A web app manifest and two PNG icons beside the page; the CSP gains
`manifest-src 'self'` and `img-src 'self'`. No service worker: current Chrome
installs from the menu without one, and a worker on the shared Pages origin
could serve old code. The computer serves the same files.

On iPhone an app added to the home screen keeps its own storage, so the
computers have to be added again there. Not tried on a real phone.

## Take a picture

A button in the menu of the viewer and in the phone's sheet. The current video
frame is drawn to a canvas and saved as `RemoteLine <date> <time>.png` on the
device that controls. Nothing is sent to the computer. A device that may only
look has it too: it sees that picture already.

## Lock on leaving

A setting of the computer, off by default: "Lock the screen when the other
device disconnects" in the window, `remoteline set lock on` on the command
line. When the device in control goes (disconnects, or the connection is
lost) and nobody takes control within 10 seconds, the screen is locked.
Not when the person at the computer disconnects them: they are there.
A device that only looks does not count.

If RemoteLine itself is started again meanwhile (an upgrade, a crash), it still
knows: a file in `$XDG_RUNTIME_DIR` is there while a lock may be due. The
device then has 60 seconds, because it has to sign in again.

Linux only: `loginctl lock-session` for the user's graphical session, which
GNOME and KDE answer. A desktop that does not listen to logind stays unlocked,
and the log says when the command failed. Windows and macOS do not offer the
setting.

## Approaches for the lock

- In the agent, on the controller losing its holder (chosen: covers every way a
  connection ends, also a page that just vanishes).
- From the page before it leaves (not chosen: a lost connection or a closed
  browser sends nothing).

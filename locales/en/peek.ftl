# Asked when a program started with peek wants to see or use windows
peek-see-request = Let a program you started see your windows?
peek-see-description = It will be able to take pictures of any window you have open.
peek-use-request = Let a program you started see and use your windows?
peek-use-description = It will be able to see any window you have open, and click and type in it as if it were you.
peek-deny = Don’t allow
peek-allow-once = Allow once
peek-allow-until-quit = Allow until it quits
peek-error-declined-until-quit = The person using this computer declined this. The program can ask again after it quits.
peek-error-not-allowed = The person using this computer didn’t allow it
peek-error-sandboxed = Sandboxed apps can’t see or use other windows
peek-error-unknown-caller = The program asking ended or couldn’t be recognized
peek-error-developer-tools-off = Developer tools are off. Turn them on in Settings → Security to let programs see and use windows
peek-error-no-caller = Couldn’t tell which program is asking
peek-error-screen-busy = The screen is locked, or a system prompt is open on it. Try again once it is gone.
peek-error-input-held = Someone is holding down keys or mouse buttons. Try again in a moment.
peek-error-input-dropped = The input was stopped because something else was under the point or had the keyboard when it arrived
peek-error-not-in-front = The window couldn’t be brought to the front
# $x and $y are the coordinates the person typed, $width and $height the size of the window's picture in pixels, all as plain digits
peek-error-outside = { $x }, { $y } is outside the window’s picture, which is { $width } × { $height }
peek-error-window-picture-late = The window’s picture wasn’t ready in time
peek-error-screen-picture-late = The screen’s picture wasn’t ready in time
# $id is a window number as peek list prints it
peek-error-no-window-id = No window has the id { $id }. peek list shows the open ones.
# $handle is a short code that names a started program
peek-error-no-window-for-handle = The program started as { $handle } has no window open
peek-error-ended-before-window = The program ended before it opened a window
# $duration is a formatted number of seconds, for example "5 sec"
peek-error-no-window-in-time = No window opened within { $duration }
peek-error-launch-not-started-by-peek = Only a program that peek run started itself can be launched
peek-error-ended-while-starting = The program ended while it was starting
# $program is a technical program name
peek-error-launch-failed = { $program } couldn’t be started
# $handle is a short code that names a started program
peek-error-unknown-handle = Nothing you started with peek run has the handle { $handle }, or it has quit
# $key is what the person typed
peek-error-unknown-key = { $key } isn’t a key peek knows
# $modifier is what the person typed. ctrl, shift, alt and super are typed as they are.
peek-error-unknown-modifier = { $modifier } isn’t a modifier. Use ctrl, shift, alt or super.
peek-error-display-owner = This display belongs to another program
peek-error-display-run = Programs in a hidden display are started by peek run
# $handle and $requested are short codes that name started programs
peek-error-display-handle = This display was started as { $handle }, not { $requested }
peek-error-mouse-button = The mouse button is 1 (left), 2 (middle) or 3 (right)
peek-error-click-count = A click can be single, double or triple

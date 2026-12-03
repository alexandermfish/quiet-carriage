# Night Train technical spec

The first release proves the foreground and pseudo-wallpaper split. See the [narrative and roadmap](NARRATIVE_ROADMAP.md) for the experience this supports.

## Version 0.1 desktop foundation

Opening Night Train automatically opens two surfaces on Windows and Linux:

- **Foreground notepad.** A small, draggable, always-on-top window with an editable text area. It opens with the app and stays visible when you switch to another normal application. You can minimize it and reopen it.
- **Background scene.** A simple borderless scene anchored to the desktop behind normal app windows. It behaves like wallpaper while Night Train runs. It takes no keyboard or pointer focus and leaves desktop icons and normal window switching usable.

Use a flat color or a rough train-window sketch. Add timers, checklists, blocking, and gameplay after the desktop foundation passes.

**Acceptance criteria.** On Windows and one named Linux desktop and display session, launch once and see both surfaces. Open and switch between ordinary apps and confirm the notepad stays above them while the scene stays behind. Edit and minimize the notepad, interact with the desktop, then quit Night Train and confirm both surfaces are gone. Record which Linux desktop and session passed before claiming wider Unix compatibility.

## Technical direction

Start with TypeScript for the notepad and scene, and Rust with Tauri for the desktop app. Keep desktop placement behind a platform-specific interface so both surfaces can launch together while each platform uses its own background integration. Try Windows and KDE Plasma 6 first, documenting the Linux display session used. Keep Lively and a Plasma QML wallpaper plugin as candidate hosts if needed to achieve the layering and launch behavior.

When gameplay is added, the app owns the itinerary, checklist, clock, and blocking state. Wallpaper and fullscreen views render that shared journey state. Use session expiry in the browser extension so a lost connection cannot leave a site blocked indefinitely.

## Later session behavior

Starting a focus leg enables opted-in site blocking. Arrival releases it immediately for the five-minute break. If the break ends before the player departs, blocking stays off. Hiding the foreground window leaves the leg running. Save unfinished work and discovered map branches across restarts.

### Window-only mode

Window-only mode fills the screen with the carriage view and suppresses ordinary input within the fullscreen experience. Show **Hold Esc to leave the window** before departure and again on incidental input. Leaving restores the desktop immediately and lets you continue the same focus leg or end it. Preserve system and accessibility shortcuts. At arrival, restore ordinary interaction and lift website blocking automatically. After a crash or restart, recover the session without reinstating fullscreen input suppression. Treat any stronger desktop-wide input restriction as a platform-specific experiment.

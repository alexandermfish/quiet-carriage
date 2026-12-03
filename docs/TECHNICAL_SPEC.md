# Night Train technical spec

The first release proves the foreground and pseudo-wallpaper split. See the [narrative and roadmap](NARRATIVE_ROADMAP.md) for the experience this supports.

## Version 0.1 desktop foundation

Opening Night Train automatically opens two surfaces on Windows and Linux:

- **Foreground notepad.** A small, draggable, always-on-top window with an editable text area. It opens with the app and stays visible when you switch to another normal application. You can minimize it and reopen it.
- **Background scene.** A simple borderless scene anchored to the desktop behind normal app windows. It behaves like wallpaper while Night Train runs. It takes no keyboard or pointer focus and leaves desktop icons and normal window switching usable.

Use a flat color or a rough train-window sketch. Add timers, checklists, blocking, and gameplay after the desktop foundation passes.

**Acceptance criteria.** Test Windows, Hyprland on Wayland, and KDE Plasma 6 on Wayland. On each, launch once and see both surfaces. Open and switch between ordinary apps and confirm the notepad stays above them while the scene stays behind. Edit and minimize the notepad, interact with the desktop, then quit Night Train and confirm both surfaces are gone. Record the tested desktop or compositor, version, display session, and any required setup.

### Testing from the first build

- Run Rust and TypeScript tests and build checks in CI on Windows and Linux from the first implementation change.
- Exercise startup and shutdown through the app's normal lifecycle with a test desktop adapter. Cover a background scene that fails to start, the fallback window behavior, and cleanup after partial startup.
- Run the acceptance checklist in real Windows, Hyprland, and KDE Plasma sessions on the first working build and before release. Record results for window stacking, focus, desktop interaction, and cleanup per environment.
- As timers and persistence land, test session transitions with a controllable clock and verify recovery after restart. Add regression coverage for restoring desktop interaction after escape, arrival, or a crash when window-only mode lands.

## Technical direction

Start with TypeScript for the notepad and scene, and Rust with Tauri for the desktop app. Aim for broad compatibility across Linux desktop environments and standalone compositors, including Wayland and X11 sessions, alongside Windows. Keep window placement and wallpaper hosting behind platform-specific interfaces so the core app runs across environments. Hyprland is an initial support target alongside Windows and KDE Plasma 6. Keep Lively and a Plasma QML wallpaper plugin as candidate hosts for their respective platforms.

Expand testing to GNOME on Wayland and an X11 session after the initial milestone. Where desktop integration is unavailable, keep the notepad usable as a normal window and offer the scene as an optional standalone window. Report support for always-on-top and wallpaper placement separately for each tested environment.

When gameplay is added, the app owns the itinerary, checklist, clock, and blocking state. Wallpaper and fullscreen views render that shared journey state. Use session expiry in the browser extension so a lost connection cannot leave a site blocked indefinitely.

## Later session behavior

Starting a focus leg enables opted-in site blocking. Arrival releases it immediately for the five-minute break. If the break ends before the player departs, blocking stays off. Hiding the foreground window leaves the leg running. Save unfinished work and discovered map branches across restarts.

### Viceroy deposits

In a later release, let players opt in to reporting completed focus legs and qualifying task completions through the shared [Viceroy](https://github.com/alexandermfish/viceroy) activity interface. Use OAuth 2.0 Authorization Code with PKCE and a browser-based consent flow. Request activity-submission permission, store tokens in the OS credential store, and support disconnecting the account. Submit the activity type, completion time, applicable duration, and stable event ID. Keep task text local. Retry failed submissions with the same ID so Viceroy can prevent duplicate credits. Keep the focus session usable while Viceroy is unavailable.

Town spending requires its own authorization. Viceroy owns the balance, earning rules, and timed spending grants. Apply those grants only to sites the player has chosen to gate through Viceroy. Focus-leg blocking still ends on arrival, and the break starts even if Viceroy is offline.

### Persistence across trains

Persist each train's installed upgrades and equipment by stable train ID. Store discovered stops, route changes, and persistent anomalies as shared railway state. Store the checklist and journey log with the player. Save the current stop and active train so resuming at a town allows boarding another available service without losing upgrades or discoveries.

### Window-only mode

Window-only mode fills the screen with the carriage view and suppresses ordinary input within the fullscreen experience. Show **Hold Esc to leave the window** before departure and again on incidental input. Leaving restores the desktop immediately and lets you continue the same focus leg or end it. Preserve system and accessibility shortcuts. At arrival, restore ordinary interaction and lift website blocking automatically. After a crash or restart, recover the session without reinstating fullscreen input suppression. Treat any stronger desktop-wide input restriction as a platform-specific experiment.

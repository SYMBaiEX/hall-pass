// JavaScript for Automation. Only the selected native client receives Apple Events.
// The host supplies the bundle ID and one fixed verb as separate arguments.
function readPlayer(app, verb, spotify, target, context) {
    if (verb === "start") {
        if (!spotify || !/^spotify:(playlist|track):[A-Za-z0-9]{22}$/.test(target))
            return {state: "error"};
        if (context) {
            if (!/^spotify:playlist:[A-Za-z0-9]{22}$/.test(context)) return {state:"error"};
            app.playTrack(target, {inContext:context});
        } else app.playTrack(target);
    }
    if (verb === "play") app.play();
    if (verb === "pause") app.pause();
    if (verb === "next") app.nextTrack();
    if (verb === "previous") app.previousTrack();
    const state = app.playerState();
    if (state === "stopped") return {state: "idle"};
    let title = "", artist = "";
    // Radio, ads, and transitions between songs can have incomplete metadata.
    try {
        title = app.currentTrack.name() || "";
        artist = app.currentTrack.artist() || "";
    } catch (e) {
        if (e.errorNumber === -1743) throw e;
    }
    let id = "";
    try { id = String(app.currentTrack.id() || ""); } catch (_) {}
    // None of these optional properties should turn a successful command into a failure.
    const result = {state: state === "playing" ? "playing" : "paused", title, artist, id};
    try {
        const secs = app.playerPosition();
        const raw = app.currentTrack.duration();
        // Music reports seconds. Spotify for Mac reports milliseconds.
        const length = spotify ? raw / 1000 : raw;
        if (Number.isFinite(length) && Number.isFinite(secs) && length > 0 &&
            length < 86400 && secs >= 0 && secs <= length) {
            result.duration = Math.round(length * 1000);
            result.position = Math.round(secs * 1000);
        }
    } catch (_) {}
    if (spotify) {
        try { result.artwork = app.currentTrack.artworkUrl() || ""; } catch (_) {}
    }
    return result;
}

// Page the collection separately from transport so unsupported streams and
// very large libraries cannot interfere with pause or skip.
function playlistPage(app, offset) {
    const list = app.currentPlaylist;
    const name = list.name();
    const tracks = list.tracks;
    const total = tracks.length;
    if (!name || !Number.isInteger(total)) return null;
    const rows = [];
    let current = "";
    try { current = app.currentTrack.persistentID(); } catch (_) {}
    for (let i = offset; i < Math.min(offset + 20, total); i++) {
        let title = "", artist = "", active = false;
        try {
            const track = tracks[i];
            title = track.name() || "";
            artist = track.artist() || "";
            active = !!current && track.persistentID() === current;
        } catch (_) {}
        rows.push({title: title || "Unavailable track", artist, current: active});
    }
    if (name !== list.name()) return null;
    return {name, total, offset, rows};
}

function run(args) {
    ObjC.import("AppKit");
    const id = args[0], verb = args[1];
    const workspace = $.NSWorkspace.sharedWorkspace;
    const url = workspace.URLForApplicationWithBundleIdentifier(id);
    if (!ObjC.unwrap(url.path)) return '{"state":"missing"}';
    const closed = Number($.NSRunningApplication.runningApplicationsWithBundleIdentifier(id).count) === 0;
    if (verb === "open" || (closed && verb === "connect")) {
        return workspace.openURL(url) ? '{"state":"opening"}' : '{"state":"error"}';
    }
    if (closed && verb !== "start") return '{"state":"closed"}';
    try {
        if (verb === "playlist" && id === "com.apple.Music") {
            return JSON.stringify(playlistPage(Application(id), Number(args[2])));
        }
        return JSON.stringify(readPlayer(Application(id), verb, id === "com.spotify.client", args[2], args[3]));
    } catch (e) {
        return e.errorNumber === -1743 || String(e).includes("-1743")
            ? '{"state":"denied"}' : '{"state":"error"}';
    }
}

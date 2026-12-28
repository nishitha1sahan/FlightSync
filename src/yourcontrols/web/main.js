/* ES5 only: the default Windows web view is IE11 */

// IE11 has no `hidden` property, which emulator.js sets
if (!("hidden" in document.createElement("div"))) {
    Object.defineProperty(HTMLElement.prototype, "hidden", {
        get: function () { return this.hasAttribute("hidden"); },
        set: function (value) {
            if (value) { this.setAttribute("hidden", ""); } else { this.removeAttribute("hidden"); }
        }
    });
}

var state = {
    phase: "Disconnected", // Disconnected, Connecting, Connected, Synchronizing, Active, Failed
    role: null,            // "host" or "client" while in a session
    control: false,
    inControl: "",
    observing: false,
    pilots: {},
    sessionCode: "",
    showCode: false,
    definition: "",
    sim: { connected: false, simulator: "", aircraft: "" },
    cloud: false
};
var settings = {};
var compatibility = [];

function byId(id) { return document.getElementById(id); }
function each(list, f) { Array.prototype.forEach.call(list, f); }
function setText(id, text) { byId(id).textContent = text; }
function show(id, visible) { byId(id).hidden = !visible; }
function invoke(data) { window.external.invoke(JSON.stringify(data)); }
function element(tag, className, text) {
    var node = document.createElement(tag);
    if (className) { node.className = className; }
    if (text !== undefined) { node.textContent = text; }
    return node;
}

function showError(text) {
    setText("error-text", text);
    show("error", !!text);
}

function showWarning(text) {
    setText("warning-text", text);
    show("warning", !!text);
}

function inSession() { return state.role !== null; }
function busy() { return state.phase === "Connecting" || inSession(); }

function showPage(name) {
    each(document.querySelectorAll("#app section"), function (page) {
        page.hidden = page.id !== "page-" + name;
    });
    each(document.querySelectorAll(".tabs button"), function (tab) {
        tab.className = tab.getAttribute("data-page") === name ? "current" : "";
    });
}

function syncText() {
    if (state.phase !== "Active") { return inSession() ? "Waiting to start" : "Off"; }
    return state.observing ? "Receiving only (observer)" : "Active";
}

function controlText() {
    if (!inSession()) { return "-"; }
    if (state.control) { return "You have control"; }
    return state.inControl ? state.inControl + " has control" : "Another pilot has control";
}

function renderPilots() {
    var list = byId("pilots");
    var names = Object.keys(state.pilots).sort();
    list.innerHTML = "";

    names.forEach(function (name) {
        var pilot = state.pilots[name];
        var item = element("li");
        var who = element("span", "who", name);
        if (state.inControl === name && !state.control) { who.appendChild(element("span", "tag", "In control")); }
        if (pilot.observer) { who.appendChild(element("span", "tag", "Observer")); }
        item.appendChild(who);

        if (state.control && !pilot.observer) {
            var give = element("button", "", "Give Control");
            give.type = "button";
            give.onclick = function () {
                give.disabled = true;
                invoke({ type: "transferControl", target: name });
            };
            item.appendChild(give);
        }

        if (state.role === "host") {
            var observe = element("button", "", pilot.observer ? "Allow Flying" : "Make Observer");
            observe.type = "button";
            observe.onclick = function () {
                pilot.observer = !pilot.observer;
                invoke({ type: "setObserver", target: name, is_observer: pilot.observer });
                render();
            };
            item.appendChild(observe);
        }

        list.appendChild(item);
    });

    setText("pilot-count", String(names.length));
    show("no-pilots", names.length === 0);
}

function render() {
    var badge = byId("phase");
    badge.textContent = state.phase;
    badge.className = "badge" + (state.phase === "Active" ? " good" :
        state.phase === "Failed" ? " bad" :
        state.phase === "Disconnected" ? "" : " busy");

    var simText = state.sim.connected ? (state.sim.simulator || "Connected") : "Not connected";
    var aircraft = state.sim.aircraft || "Unknown";
    var role = state.role === "host" ? "Host" : state.role === "client" ? "Pilot (joined)" : "None";

    setText("s-sim", simText);
    setText("s-aircraft", aircraft);
    setText("s-role", role);
    setText("s-control", controlText());

    show("idle", !inSession());
    show("session", inSession());
    show("cancel-connect", state.phase === "Connecting");
    setText("d-status", state.phase);
    setText("d-role", role);
    setText("d-sim", simText);
    setText("d-aircraft", aircraft);
    // A host uses its own choice. A joiner gets the definition from the host.
    var chosen = byId("aircraft-select").value.split("/").pop().replace(".yaml", "");
    setText("d-definition", (state.role === "client" ? state.definition : chosen) || "None");
    setText("d-sync", syncText());
    setText("d-control", controlText());

    var hasCode = state.role === "host" && state.sessionCode !== "";
    var masked = settings.streamer_mode && !state.showCode;
    show("d-code-label", hasCode);
    show("d-code", hasCode);
    show("show-code", hasCode && settings.streamer_mode);
    show("copy-code", hasCode);
    setText("d-code", masked ? "Hidden" : state.sessionCode);
    setText("show-code", state.showCode ? "Hide" : "Show");
    byId("join-address").type = settings.streamer_mode && inSession() ? "password" : "text";

    byId("take-control").disabled = state.control || state.observing || state.phase !== "Active";
    show("observe", state.role === "client");
    byId("observe").disabled = state.observing || state.phase !== "Active";

    byId("host-submit").disabled = busy();
    byId("join-submit").disabled = busy();
    byId("settings-save").disabled = busy();
    byId("settings-defaults").disabled = busy();
    byId("aircraft-select").disabled = busy();
    show("settings-locked", busy());

    renderPilots();

    if (typeof EmulatorSetConnectionState === "function" && render.wasInSession !== inSession()) {
        render.wasInSession = inSession();
        EmulatorSetConnectionState(inSession(), state.role === "client");
    }
}

function endSession(phase) {
    state.phase = phase;
    state.role = null;
    state.control = false;
    state.inControl = "";
    state.observing = false;
    state.pilots = {};
    state.sessionCode = "";
    state.showCode = false;
    showWarning("");
    setText("d-ping", "-");
    setText("d-loss", "-");
    setText("d-rate", "-");
}

/* Forms */

function parsePort(text) {
    if (!/^\s*\d{1,5}\s*$/.test(text)) { return null; }
    var port = parseInt(text, 10);
    return port >= 1 && port <= 65535 ? port : null;
}

function validName(text) {
    var name = text.trim();
    return name.length >= 1 && name.length <= 64;
}

function isIpv4(text) {
    var parts = text.split(".");
    return parts.length === 4 && parts.every(function (p) { return /^\d{1,3}$/.test(p) && +p <= 255; });
}

// Rust does the exact IPv6 parsing and rejects what does not parse
function isIpv6(text) { return text.indexOf(":") !== -1 && /^[0-9a-fA-F:.]+$/.test(text); }

function isHostname(text) {
    return /^[A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?(\.[A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?)*$/.test(text) &&
        !/^[\d.]+$/.test(text);
}

function hostRequest() {
    var name = byId("host-name").value.trim();
    var method = byId("host-method").value;
    var port = parsePort(byId("host-port").value);

    if (!validName(name)) { return { error: "Enter a pilot name of 1 to 64 characters." }; }
    if (!byId("aircraft-select").value) { return { error: "Choose your aircraft before hosting." }; }
    if (method === "direct" && port === null) { return { error: "Enter a port number from 1 to 65535." }; }

    return { data: {
        type: "startServer",
        username: name,
        method: method,
        port: port || 0,
        is_ipv6: byId("host-ipv").value === "6",
        use_upnp: true
    } };
}

function joinRequest() {
    var name = byId("join-name").value.trim();
    var method = byId("join-method").value;
    var data = {
        type: "connect",
        username: name,
        method: method,
        isipv6: byId("join-ipv").value === "6",
        session_id: null,
        ip: null,
        hostname: null,
        port: null
    };

    if (!validName(name)) { return { error: "Enter a pilot name of 1 to 64 characters." }; }

    if (method === "direct") {
        var address = byId("join-address").value.trim();
        if (isIpv4(address) || isIpv6(address)) {
            data.ip = address;
        } else if (isHostname(address)) {
            data.hostname = address;
        } else {
            return { error: "Enter the host's IP address or hostname." };
        }
        data.port = parsePort(byId("join-port").value);
        if (data.port === null) { return { error: "Enter a port number from 1 to 65535." }; }
    } else {
        data.session_id = byId("join-code").value.trim().toUpperCase();
        if (!data.session_id) { return { error: "Enter the session code." }; }
    }

    return { data: data };
}

function submit(request) {
    if (busy()) { return; }
    if (request.error) { showError(request.error); return; }
    showError("");
    state.phase = "Connecting";
    showPage("dashboard");
    render();
    invoke(request.data);
}

function settingsRequest() {
    var name = byId("set-name").value.trim();
    var port = parsePort(byId("set-port").value);
    var timeout = byId("set-timeout").value.trim();

    if (name && !validName(name)) { return { error: "The pilot name is too long." }; }
    if (port === null) { return { error: "Enter a port number from 1 to 65535." }; }
    if (!/^\d{1,2}$/.test(timeout) || +timeout < 1 || +timeout > 30) {
        return { error: "The timeout must be from 1 to 30 seconds." };
    }

    return { data: {
        name: name,
        port: port,
        conn_timeout: +timeout,
        ip: settings.ip || "",
        ui_dark_theme: byId("set-dark").checked,
        streamer_mode: byId("set-streamer").checked,
        instructor_mode: byId("set-instructor").checked,
        diagnostic_logging: byId("set-diagnostic").checked
    } };
}

function loadSettings(next) {
    settings = next;
    byId("set-name").value = next.name;
    byId("host-name").value = next.name;
    byId("join-name").value = next.name;
    byId("set-port").value = next.port;
    byId("host-port").value = next.port;
    byId("join-port").value = next.port;
    byId("set-timeout").value = next.conn_timeout;
    byId("join-address").value = next.ip;
    byId("set-dark").checked = next.ui_dark_theme;
    byId("set-streamer").checked = next.streamer_mode;
    byId("set-instructor").checked = next.instructor_mode;
    byId("set-diagnostic").checked = next.diagnostic_logging;
    document.body.className = next.ui_dark_theme ? "" : "light";
}

function methodChanged() {
    show("host-port-row", byId("host-method").value === "direct");
    show("join-code-row", byId("join-method").value === "cloudServer");
    show("join-address-row", byId("join-method").value === "direct");
}

// Cloud methods only work when the program was built with a rendezvous server
function setCloud(available) {
    state.cloud = available;
    each(document.querySelectorAll("#host-method option, #join-method option"), function (option) {
        if (option.value !== "direct" && !available) { option.parentNode.removeChild(option); }
    });
    if (available) {
        byId("host-method").value = "cloudServer";
        byId("join-method").value = "cloudServer";
    }
    methodChanged();
}

/* Aircraft */

function addAircraft(sim, file) {
    var option = element("option", "", sim.replace("FS", "MSFS ") + ": " + file.replace(".yaml", ""));
    option.value = sim + "/" + file;
    byId("aircraft-select").appendChild(option);
}

function selectAircraft(path) {
    var match = /(FS20\d\d)[\\\/]aircraft[\\\/](.+)$/.exec(path) || /(FS20\d\d)[\\\/](.+)$/.exec(path);
    if (match) { byId("aircraft-select").value = match[1] + "/" + match[2]; }
}

function renderCompatibility() {
    var search = byId("compat-search").value.toLowerCase();
    var filter = byId("compat-filter").value;
    var list = byId("compat-list");
    var count = 0;
    list.innerHTML = "";

    compatibility.forEach(function (aircraft) {
        if (aircraft.name.toLowerCase().indexOf(search) === -1) { return; }
        if (filter && !aircraft[filter]) { return; }
        count += 1;

        var row = element("div", "row");
        row.appendChild(element("span", "title", aircraft.name));
        [["fs2020", "MSFS 2020"], ["fs2024", "MSFS 2024"]].forEach(function (sim) {
            var profile = aircraft[sim[0]];
            if (!profile) { return; }
            var broken = profile.missing.length > 0;
            row.appendChild(element("div", "detail", sim[1] + ": " +
                (broken ? "Partially supported (missing files: " + profile.missing.join(", ") + ")" : "Definition available") +
                ", untested" +
                (profile.listed_version ? ". Listed by original project for " + profile.listed_version : "")));
            row.appendChild(element("div", "detail", "Shared modules: " +
                (profile.modules.length ? profile.modules.join(", ") : "none, own entries only")));
        });
        list.appendChild(row);
    });

    setText("compat-count", count + " of " + compatibility.length + " aircraft");
}

function copyText(text) {
    if (window.clipboardData) {
        window.clipboardData.setData("Text", text);
        return;
    }
    var area = element("textarea", "", text);
    document.body.appendChild(area);
    area.select();
    document.execCommand("copy");
    document.body.removeChild(area);
}

/* Messages from the application */

function pilot(name) {
    if (!state.pilots[name]) { state.pilots[name] = { observer: false }; }
    return state.pilots[name];
}

var handlers = {
    attempt: function () { state.phase = "Connecting"; },
    connected: function () {
        state.role = "client";
        state.phase = "Synchronizing";
    },
    server: function () {
        state.role = "host";
        state.phase = "Active";
    },
    // Cloud Host: the server told us we are the host
    host: function () { state.role = "host"; },
    active: function () {
        if (inSession()) { state.phase = "Active"; }
    },
    server_fail: function (reason) {
        endSession("Failed");
        showError("Could not host: " + reason);
    },
    client_fail: function (reason) {
        var wanted = reason === "Stopped.";
        endSession(wanted ? "Disconnected" : "Failed");
        showError(wanted ? "" : "Session ended: " + reason);
    },
    error: function (text) {
        if (!inSession()) { state.phase = "Failed"; }
        showError(text);
    },
    warning: showWarning,
    control: function () {
        state.control = true;
        state.inControl = "";
    },
    lostcontrol: function () { state.control = false; },
    set_incontrol: function (name) {
        state.control = false;
        state.inControl = name;
    },
    newconnection: pilot,
    lostconnection: function (name) {
        delete state.pilots[name];
        if (state.inControl === name) { state.inControl = ""; }
    },
    set_observing: function (name) { pilot(name).observer = true; },
    set_not_observing: function (name) { pilot(name).observer = false; },
    observing: function () { state.observing = true; },
    stop_observing: function () { state.observing = false; },
    session: function (code) { state.sessionCode = code; },
    sim_status: function (json) { state.sim = JSON.parse(json); },
    definition: function (name) { state.definition = name.replace(".yaml", ""); },
    about: function (json) {
        var about = JSON.parse(json);
        setText("version", "v" + about.version);
        setText("about-version", about.version);
        setCloud(about.cloud);
    },
    add_fs2020_aircraft: function (file) { addAircraft("FS2020", file); },
    add_fs2024_aircraft: function (file) { addAircraft("FS2024", file); },
    set_aircraft: selectAircraft,
    compatibility: function (json) {
        compatibility = JSON.parse(json);
        renderCompatibility();
    },
    config_msg: function (json) { loadSettings(JSON.parse(json)); },
    metrics: function (json) {
        var m = JSON.parse(json);
        setText("d-ping", m.ping.toFixed(0) + " ms");
        setText("d-loss", (m.packetLoss * 100).toFixed(1) + "%");
        setText("d-rate", m.receiveBandwidth.toFixed(1) + " / " + m.sentBandwidth.toFixed(1) + " KB/s");
    }
};

function MessageReceived(message) {
    var handler = handlers[message.type];
    if (handler) {
        handler(message.data);
        // Metrics arrive often and only change their own fields
        if (message.type !== "metrics" && message.type.indexOf("add_") !== 0) { render(); }
    }
    if (typeof EmulatorMessageReceived === "function") { EmulatorMessageReceived(message); }
}

/* Events */

each(document.querySelectorAll(".tabs button"), function (tab) {
    tab.onclick = function () { showPage(tab.getAttribute("data-page")); };
});
byId("go-host").onclick = function () { showPage("host"); };
byId("go-join").onclick = function () { showPage("join"); };
byId("join-cancel").onclick = byId("host-cancel").onclick = function () { showPage("dashboard"); };
byId("error-close").onclick = function () { showError(""); };
byId("warning-close").onclick = function () { showWarning(""); };
byId("host-method").onchange = byId("join-method").onchange = methodChanged;

byId("host-form").onsubmit = function (e) {
    e.preventDefault();
    submit(hostRequest());
};
byId("join-form").onsubmit = function (e) {
    e.preventDefault();
    submit(joinRequest());
};
byId("settings-form").onsubmit = function (e) {
    e.preventDefault();
    var request = settingsRequest();
    if (request.error) { showError(request.error); return; }
    showError("");
    setText("settings-saved", "Saved.");
    invoke({ type: "updateConfig", new_config: request.data });
};
byId("settings-defaults").onclick = function () {
    showError("");
    setText("settings-saved", "Defaults restored.");
    invoke({ type: "restoreDefaults" });
};

byId("aircraft-select").onchange = function () {
    var parts = this.value.split("/");
    invoke({ type: "loadAircraft", sim: parts[0] || "", config_file_name: parts[1] || "" });
};
byId("disconnect").onclick = byId("cancel-connect").onclick = function () {
    invoke({ type: "disconnect" });
};
byId("take-control").onclick = function () {
    this.disabled = true;
    invoke({ type: "forceTakeControl" });
};
byId("observe").onclick = function () {
    this.disabled = true;
    invoke({ type: "goObserver" });
};
byId("show-code").onclick = function () {
    state.showCode = !state.showCode;
    render();
};
byId("copy-code").onclick = function () { copyText(state.sessionCode); };
byId("public-ip").onclick = function () {
    var request = new XMLHttpRequest();
    request.onload = function () { setText("public-ip-value", request.responseText.slice(0, 64)); };
    request.onerror = function () { setText("public-ip-value", "Could not look it up."); };
    request.open("GET", "https://api" + (byId("host-ipv").value === "6" ? "6" : "") + ".ipify.org");
    request.send();
};
byId("compat-search").oninput = byId("compat-search").onkeyup = renderCompatibility;
byId("compat-filter").onchange = renderCompatibility;

window.addEventListener("load", function () {
    showPage("dashboard");
    methodChanged();
    render();
    invoke({ type: "startup" });
});

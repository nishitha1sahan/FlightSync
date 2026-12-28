"""Drives the interface in a headless browser with the Rust side stubbed out.

Run from the repository root: python scripts/gui_test.py [screenshot-directory]
Needs Playwright with Chromium. It does not test the IE11 engine used on Windows.
"""
import json
import pathlib
import sys

from playwright.sync_api import sync_playwright

WEB = pathlib.Path(__file__).resolve().parent.parent / "src" / "yourcontrols" / "web"


def read(name):
    return (WEB / name).read_text(encoding="utf-8")


PAGE = (
    "<!DOCTYPE html><html><head><meta charset='utf-8'><style>" + read("stylesheet.css")
    + "</style></head><body>" + read("index.html") + read("emulator.html")
    + "<script>window.sent=[];Object.defineProperty(window,'external',{value:{invoke:function(m){sent.push(JSON.parse(m))}}});</script>"
    + "<script>" + read("emulator.js") + "</script><script>" + read("main.js") + "</script></body></html>"
)

CONFIG = {
    "name": "", "port": 25071, "conn_timeout": 5, "ip": "", "ui_dark_theme": True,
    "streamer_mode": False, "instructor_mode": False, "diagnostic_logging": False,
}


class Gui:
    def __init__(self, browser, cloud=False):
        self.page = browser.new_page(viewport={"width": 1040, "height": 860})
        self.errors = []
        self.page.on("pageerror", lambda e: self.errors.append(str(e)))
        self.page.set_content(PAGE, wait_until="load")
        self.send("about", json.dumps({"version": "0.1.0-alpha", "cloud": cloud}))
        self.send("add_fs2020_aircraft", "Asobo C172.yaml")
        self.send("config_msg", json.dumps(CONFIG))

    def send(self, kind, data=""):
        self.page.evaluate("m => MessageReceived(m)", {"type": kind, "data": data})

    def sent(self, kind):
        return [m for m in self.page.evaluate("window.sent") if m["type"] == kind]

    def text(self, selector):
        return self.page.inner_text(selector)

    def click(self, selector):
        self.page.click(selector)

    def tab(self, name):
        self.click(f".tabs button[data-page={name}]")


def test_startup(browser):
    gui = Gui(browser)
    assert len(gui.sent("startup")) == 1
    assert gui.text("#phase") == "Disconnected"
    assert gui.text("#s-sim") == "Not connected"
    assert gui.page.locator("#host-method option").count() == 1, "cloud hidden"
    return gui


def test_host_form(browser):
    gui = Gui(browser)
    gui.tab("host")
    gui.click("#host-submit")
    assert "pilot name" in gui.text("#error")
    gui.page.fill("#host-name", "Captain")
    gui.click("#host-submit")
    assert "aircraft" in gui.text("#error")
    gui.page.select_option("#aircraft-select", "FS2020/Asobo C172.yaml")
    assert gui.sent("loadAircraft")[0]["config_file_name"] == "Asobo C172.yaml"
    gui.page.fill("#host-port", "70000")
    gui.click("#host-submit")
    assert "port" in gui.text("#error")
    assert not gui.sent("startServer")
    gui.page.fill("#host-port", "25071")
    gui.click("#host-submit")
    request = gui.sent("startServer")[0]
    assert request["method"] == "direct" and request["port"] == 25071
    assert gui.text("#phase") == "Connecting"
    assert gui.page.is_disabled("#host-submit")
    return gui


def test_join_form(browser):
    gui = Gui(browser)
    gui.tab("join")
    gui.page.fill("#join-name", "FO")
    for bad in ["", "not a host!", "999.1.1.1"]:
        gui.page.fill("#join-address", bad)
        gui.click("#join-submit")
        assert "IP address" in gui.text("#error"), bad
    gui.page.fill("#join-address", "my-host.example")
    gui.click("#join-submit")
    request = gui.sent("connect")[0]
    assert request["hostname"] == "my-host.example" and request["ip"] is None
    gui.click("#cancel-connect")
    assert gui.sent("disconnect")
    return gui


def test_session_and_control(browser):
    gui = Gui(browser)
    gui.send("connected")
    assert gui.text("#phase") == "Synchronizing"
    assert gui.page.is_disabled("#take-control")
    gui.send("lostcontrol")
    gui.send("newconnection", "<img src=x onerror=alert(1)>")
    gui.send("set_incontrol", "<img src=x onerror=alert(1)>")
    assert gui.page.locator("#pilots img").count() == 0, "names are shown as text"
    gui.send("sim_status", json.dumps({"connected": True, "simulator": "Sim 1.0", "aircraft": "C172"}))
    gui.send("active")
    assert gui.text("#phase") == "Active"
    assert gui.page.is_enabled("#take-control")
    gui.click("#take-control")
    assert gui.sent("forceTakeControl")
    gui.send("control")
    assert gui.page.is_disabled("#take-control")
    gui.click("#pilots button")
    assert gui.sent("transferControl")
    gui.send("metrics", json.dumps({"ping": 41.6, "packetLoss": 0.01, "receiveBandwidth": 2,
                                    "sentBandwidth": 3}))
    assert gui.text("#d-ping") == "42 ms"
    gui.send("observing")
    assert "observer" in gui.text("#d-sync")
    gui.tab("settings")
    assert gui.page.is_disabled("#settings-save")
    gui.tab("dashboard")
    gui.click("#disconnect")
    assert gui.sent("disconnect")
    gui.send("client_fail", "Stopped.")
    assert gui.text("#phase") == "Disconnected"
    assert gui.page.is_hidden("#error")
    assert gui.page.is_visible("#idle")
    return gui


def test_host_session_and_errors(browser):
    gui = Gui(browser)
    gui.send("config_msg", json.dumps(dict(CONFIG, streamer_mode=True)))
    gui.send("definition", "Received from host")
    gui.page.evaluate("document.getElementById('aircraft-select').value = 'FS2020/Asobo C172.yaml'")
    gui.send("server")
    assert gui.text("#d-definition") == "Asobo C172"
    gui.send("control")
    gui.send("session", "ABCD")
    gui.send("newconnection", "FO")
    assert gui.text("#d-code") == "Hidden"
    gui.click("#show-code")
    assert gui.text("#d-code") == "ABCD"
    gui.click("#pilots button:has-text('Make Observer')")
    assert gui.sent("setObserver")[0]["is_observer"] is True
    assert gui.page.locator("#pilots button:has-text('Give Control')").count() == 0
    gui.send("warning", "The aircraft changed.")
    assert "changed" in gui.text("#warning")
    gui.send("lostconnection", "FO")
    assert gui.text("#pilot-count") == "0"
    gui.send("client_fail", "Connection timed out")
    assert gui.text("#phase") == "Failed"
    assert "timed out" in gui.text("#error")
    return gui


def test_settings_and_compatibility(browser):
    gui = Gui(browser)
    gui.tab("settings")
    gui.page.fill("#set-timeout", "99")
    gui.click("#settings-save")
    assert not gui.sent("updateConfig")
    gui.page.fill("#set-timeout", "10")
    gui.click("#set-diagnostic")
    gui.click("#settings-save")
    saved = gui.sent("updateConfig")[0]["new_config"]
    assert saved["conn_timeout"] == 10 and saved["diagnostic_logging"] is True
    gui.click("#settings-defaults")
    assert gui.sent("restoreDefaults")
    profile = {"listed_version": "v1", "modules": ["lights"], "missing": []}
    gui.send("compatibility", json.dumps([
        {"name": "Alpha", "fs2020": profile, "fs2024": None},
        {"name": "Bravo", "fs2020": None, "fs2024": dict(profile, missing=["gear"])},
    ]))
    gui.tab("aircraft")
    assert gui.text("#compat-count") == "2 of 2 aircraft"
    assert "Partially supported" in gui.text("#compat-list")
    gui.page.fill("#compat-search", "alp")
    assert gui.text("#compat-count") == "1 of 2 aircraft"
    return gui


def main():
    shots = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
    failed = 0
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        tests = [(k, v) for k, v in globals().items() if k.startswith("test_")]
        for name, test in tests:
            try:
                gui = test(browser)
                assert not gui.errors, gui.errors
                print("ok  ", name)
                if shots:
                    gui.page.screenshot(path=str(shots / f"{name}.png"))
            except Exception as error:  # report every failing test
                failed += 1
                print("FAIL", name, error)
        browser.close()
    print(f"{len(tests) - failed} passed, {failed} failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()

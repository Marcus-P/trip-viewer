"""Lifecycle and window checks for the F12 WebDriver session."""

import subprocess
import sys

from guard import reap


class CleanupError(RuntimeError):
    pass


class IncompleteMeasurement(ValueError):
    pass


def close_browser(browser):
    # This sequential worker is a subreaper. When the driver exits, any
    # surviving browser processes become our children, even after setsid().
    driver = browser.driver
    if driver.poll() is None:
        driver.terminate()
        try:
            driver.wait(timeout=2)
        except subprocess.TimeoutExpired:
            driver.kill()
            try:
                driver.wait(timeout=2)
            except subprocess.TimeoutExpired as error:
                raise CleanupError(
                    f"WebKit driver PID {driver.pid} did not exit after SIGKILL"
                ) from error
    try:
        reap(timeout=5)
    except TimeoutError as error:
        raise CleanupError(str(error)) from error


def window_conditions(player, expected):
    # Wayland does not expose the terminal's output to WebDriver. X11 can
    # also report aggregate screen geometry. Use human confirmation in both.
    print(
        "Move Trip Viewer to the monitor with this terminal and maximize it using "
        "the window manager. Keep it visible. Press Enter in the terminal when ready.",
        flush=True,
    )
    if not sys.stdin.isatty() or not sys.stdin.readline():
        raise IncompleteMeasurement("A terminal is required to confirm monitor placement.")
    value = player.run("""
        return {
            visible: !document.hidden, fullscreen: !!document.fullscreenElement,
            screen_width: screen.width, screen_height: screen.height,
            available_width: screen.availWidth, available_height: screen.availHeight,
            scale: devicePixelRatio, width: outerWidth, height: outerHeight,
            viewport_width: innerWidth, viewport_height: innerHeight
        };
    """)
    if (
        not value.pop("visible")
        or value.pop("fullscreen")
        or min(value["available_width"], value["available_height"]) <= 0
        or abs(value["width"] - value["available_width"]) > 64
        or abs(value["height"] - value["available_height"]) > 64
    ):
        raise IncompleteMeasurement(
            "Window is hidden, fullscreen, or not near the available screen size."
        )
    value["monitor"] = "terminal monitor, operator confirmed"
    if expected and expected != value:
        raise IncompleteMeasurement("Window or display geometry differs from the earlier run.")
    return value

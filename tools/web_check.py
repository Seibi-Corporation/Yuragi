"""Uses an exported page in a real browser, as a person does.

    cargo test --test yuragi_tests files_for_a_browser -- --ignored
    python3 tools/web_check.py
"""

from pathlib import Path

from playwright.sync_api import Page, sync_playwright

SAMPLE = Path(__file__).parents[1] / "build/web/sample.html"


def use(page: Page) -> None:
    page.goto(SAMPLE.as_uri())
    button = lambda name: page.get_by_role("button", name=name)

    # A state after another, and the keyboard.
    button("Abrir").click()
    page.wait_for_timeout(500)
    assert page.get_by_text("Abierto").is_visible()
    before = button("Mover").bounding_box()
    button("Mover").focus()
    page.keyboard.press("Enter")
    page.wait_for_timeout(500)
    assert button("Mover").bounding_box()["y"] > before["y"] + 50

    # Another page, with parts that are joined.
    button("Siguiente").click()
    page.wait_for_timeout(300)
    light, speed = page.get_by_role("switch"), page.get_by_role("slider")
    light.click()
    assert light.get_attribute("aria-checked") == "true"
    box = speed.bounding_box()
    page.mouse.click(box["x"] + box["width"] * 0.8, box["y"] + box["height"] * 0.3)
    assert int(speed.get_attribute("aria-valuenow")) > 60
    speed.press("ArrowLeft")
    button("Surprise").click()
    assert light.get_attribute("aria-checked") == "false", "its script turns the light"

    # Every page opens.
    for tab in page.locator("nav button").all():
        tab.click()
        page.wait_for_timeout(200)


def main() -> None:
    with sync_playwright() as tools:
        browser = tools.chromium.launch()
        for motion in ("no-preference", "reduce"):
            page = browser.new_page(reduced_motion=motion)
            wrong: list[str] = []
            page.on("pageerror", lambda error: wrong.append(str(error)))
            use(page)
            assert not wrong, wrong
        print("the page answers")


if __name__ == "__main__":
    main()

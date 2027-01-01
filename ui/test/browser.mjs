import { chromium } from "playwright-core";
import assert from "node:assert/strict";
import { preview } from "vite";
const server = await preview({
  base: "/plant/",
  build: { outDir: "dist-demo" },
  preview: { host: "127.0.0.1", port: 4217 },
});
const browser = await chromium.launch({ channel: "chrome" });
try {
  const errors = [];
  for (const width of [1440, 1280, 1024, 768, 390, 360, 320]) {
    const page = await browser.newPage({
      viewport: { width, height: 930 },
      isMobile: width < 1100,
    });
    page.setDefaultTimeout(2500);
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("request", (r) => {
      if (r.url().includes("/api/")) errors.push(r.url());
    });
    page.on("websocket", (s) => errors.push(s.url()));
    page.on("dialog", (d) => d.accept());
    await page.goto(server.resolvedUrls.local[0]);
    await page.waitForSelector("article");
    assert.equal(await page.locator("article").count(), 6);
    const click = (name) =>
      page.getByText(name, { exact: true }).first().click();
    async function check(route) {
      await page.evaluate(() => document.fonts.ready);
      const result = await page.evaluate(() => [
        innerWidth,
        document.documentElement.scrollWidth,
        document.querySelector("article").offsetWidth,
        document.querySelector("article").offsetHeight,
      ]);
      console.log(width, route, ...result);
      assert.equal(result[1], width);
      if (process.env.SHOTS)
        await page.screenshot({ path: `node_modules/${width}-${route}.png` });
      if ([1440, 390].includes(width)) {
        await page.addScriptTag({ path: "node_modules/axe-core/axe.min.js" });
        const issues = await page.evaluate(async () =>
          (await window.axe.run()).violations.map((v) => [
            v.id,
            v.nodes[0].target,
          ]),
        );
        if (issues.length) errors.push(issues);
      }
    }
    await check("overview");
    await click("Pause");
    await click("20×");
    await click("Stop");
    await click("Start");
    await click("Inject Fault");
    await click("Clear Fault");
    await click("Simulate Outage");
    await click("Restore Power");
    const [download] = await Promise.all([
      page.waitForEvent("download"),
      click("Save File"),
    ]);
    const saved = await download.path();
    // Three minutes of history, so the replay ends after nine ticks at 20x.
    await page.setInputFiles("input[type=file]", saved);
    await click("20×");
    await page.getByText("Passed", { exact: true }).waitFor({ timeout: 15000 });
    await check("scenario");
    await page.setInputFiles("input[type=file]", {
      name: "wrong.json",
      mimeType: "application/json",
      buffer: Buffer.from(
        '{"name":"Wrong on purpose","steps":[{"at":0,"expect":{"machine":"boiler","alarm":"Burner lockout"}}]}',
      ),
    });
    await page.getByText("0 s: boiler alarm is").waitFor();
    await check("scenario-failed");
    await page.setInputFiles("input[type=file]", {
      name: "broken.json",
      mimeType: "application/json",
      buffer: Buffer.from("{"),
    });
    await page.getByText("not valid JSON").waitFor();
    await click("History");
    await check("detail");
    await page.keyboard.press("Escape");
    await click("Reset");
    // Reset closes the scenario, so its panel shows the hint again.
    await page.getByText("Save everything since the last reset").waitFor();
    await click("বাংলা");
    // A steady reading draws a flat line, which Playwright counts as hidden.
    await page.waitForSelector("article polyline", { state: "attached" });
    await page.waitForSelector("html[lang=bn]");
    await check("bn");
    await click("ইতিহাস");
    await check("bn-detail");
    await page.close();
  }
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
  server.httpServer.close();
}

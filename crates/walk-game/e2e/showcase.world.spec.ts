import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

type SampleGame = {
  ui(): { nodes: Record<string, number[]>; texts: Record<string, string> };
  destinations(): { open: string; reads: {status: string}[] };
};

async function ui(page: Page) {
  return page.evaluate(() => (window as unknown as {__walkGame: SampleGame}).__walkGame.ui());
}

async function press(page: Page, key: string, touch = false) {
  await expect.poll(async () => (await ui(page)).nodes[key]).toBeDefined();
  await page.waitForTimeout(140);
  const [x,y,w,h] = (await ui(page)).nodes[key];
  const cx = x + w / 2, cy = y + h / 2;
  expect(cx).toBeLessThan(page.viewportSize()!.width);
  expect(cy).toBeLessThan(page.viewportSize()!.height);
  if (touch) await page.touchscreen.tap(cx,cy);
  else {
    await page.mouse.move(cx,cy);
    await page.waitForTimeout(110);
    await page.mouse.click(cx,cy,{delay:110});
  }
}

async function boot(page: Page, offline = false) {
  const calls: string[] = [];
  page.on("request", r => { if (new URL(r.url()).pathname.startsWith("/api/")) calls.push(r.url()); });
  await page.route("**/config.json", route => route.fulfill(offline ? {status:503,body:""} : {json:{}}));
  await page.goto("/");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: SampleGame}).__walkGame?.ui()?.nodes?.["hud.demo"]);
  return calls;
}

test("Meridian demo connects contracts, diagrams, schedules and strategy locally", async ({page},info) => {
  test.setTimeout(t(100_000));
  const calls = await boot(page);
  const click = (key: string) => press(page,key);
  const check = (key: string) => expect.poll(async () => (await ui(page)).texts[key]);
  const capture = async (name: string) => {
    await page.waitForTimeout(350);
    await page.screenshot({path:info.outputPath(name+".png")});
  };
  await click("hud.demo");
  await check("showcase.bdd.progress").toContain("3 / 4");
  await capture("contract");
  await click("showcase.bdd.step.1");
  await click("showcase.bdd.run");
  await check("showcase.bdd.progress").toContain("4 / 4");
  await click("showcase.bdd.scenario.2");
  await capture("evidence");
  await click("showcase.gantt");
  await check("showcase.gantt.finish").toContain("W10");
  await click("showcase.gantt.critical");
  await click("showcase.gantt.delay");
  await check("showcase.gantt.finish").toContain("W12");
  await click("showcase.gantt.task.2");
  await check("showcase.gantt.detail").toContain("5 weeks");
  await capture("schedule");
  await click("showcase.architecture");
  for (const [i,title] of ["Account access","Valid?","Sign token"].entries()) {
    await click("demo.arch.tab."+i);
    await click("demo.arch.item.1");
    await check("demo.arch.detail").toContain(title);
    await capture(["archimate","bpmn","uml"][i]);
  }
  await click("showcase.strategy");
  for (const [i,name] of ["business","operating","market"].entries()) {
    await click("showcase.strategy.view."+i);
    await click("showcase.strategy.block.3");
    await capture(name);
  }
  await check("showcase.strategy.detail").toContain("renewal");
  await click("showcase.library");
  await expect.poll(async () => Object.keys((await ui(page)).nodes).filter(key => key.startsWith("showcase.open/")).length).toBeGreaterThanOrEqual(96);
  await capture("library");
  await click("showcase.close");
  await expect.poll(async () => (await ui(page)).nodes.showcase).toBeUndefined();
  await click("hud.demo");
  await check("showcase.bdd.progress").toContain("3 / 4");
  expect(calls).toEqual([]);
});

test.describe("guest phone", () => {
  test.use({hasTouch:true,viewport:{width:390,height:844}});
  test("offline Meridian diagrams remain accessible by touch", async ({page},info) => {
    const calls = await boot(page,true);
    const tap = (key: string) => press(page,key,true);
    await tap("hud.demo");
    for (const [tab,key] of [["bdd","showcase.bdd.progress"],["architecture","demo.arch.detail"],["gantt","showcase.gantt.finish"],["strategy","showcase.strategy.detail"]]) {
      await tap("showcase."+tab);
      await expect.poll(async () => (await ui(page)).nodes[key]).toBeDefined();
      await page.waitForTimeout(250);
      await page.screenshot({path:info.outputPath(tab+"-mobile.png")});
    }
    await tap("showcase.close");
    await expect.poll(async () => (await ui(page)).nodes.showcase).toBeUndefined();
    expect(calls).toEqual([]);
  });
});

test("extended guest catalog reads stay off the live bridge", async ({page},info) => {
  test.setTimeout(t(90_000));
  const calls=await boot(page);
  for (const path of ["/architecture","/board/access","/projects/meridian","/projects/meridian/wp/813","/operations","/research/evidence","/marketing","/strategy/operating-model"]) {
    await page.evaluate(path => {location.hash="#/floor/5/dest"+path;},path);
    await page.waitForFunction(path => {
      const d=(window as unknown as {__walkGame: SampleGame}).__walkGame.destinations();
      return d.open===path && d.reads.length>0 && d.reads.every(r=>r.status==="ready");
    },path);
    await expect.poll(async () => (await ui(page)).nodes["dest.demo.label"]).toBeDefined();
    if (path==="/board/access") await page.screenshot({path:info.outputPath("board.png")});
  }
  await press(page,"dest.showcase");
  await expect.poll(async () => (await ui(page)).nodes["showcase.strategy.detail"]).toBeDefined();
  expect(calls).toEqual([]);
});

test("guest library resolves every sample and never calls the tenant API", async ({page}) => {
  test.setTimeout(t(150_000));
  const calls = await boot(page);
  await press(page,"hud.demo");
  await press(page,"showcase.library");
  const prefix = "showcase.open";
  await expect.poll(async () => (await ui(page)).nodes[prefix+"/architecture"]).toBeDefined();
  const paths = Object.keys((await ui(page)).nodes)
    .filter(key => key.startsWith(prefix+"/")).map(key => key.slice(prefix.length));
  expect(paths.length).toBeGreaterThanOrEqual(96);
  await press(page,prefix+"/design/adm");
  await expect.poll(async () => (await ui(page)).nodes["dest.demo.label"]).toBeDefined();
  for (const path of paths) {
    await test.step(path, async () => {
      await page.evaluate(path => {location.hash="#/floor/5/dest"+path;},path);
      await page.waitForFunction(path => {
        const d=(window as unknown as {__walkGame: SampleGame}).__walkGame.destinations();
        return d.open===path && d.reads.every(r=>r.status==="ready");
      },path,{timeout:t(5_000)});
      expect(calls).toEqual([]);
    });
  }
});

import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

type SampleGame = {
  ui(): { nodes: Record<string, number[]>; texts: Record<string, string>; focus: string | null };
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

const text = (page: Page, key: string, timeout = 5_000) =>
  expect.poll(async () => (await ui(page)).texts[key], {timeout: t(timeout)});

// Record every status the board publishes while `act` runs the contract suite.
async function statuses(page: Page, act: () => Promise<void>) {
  const timer = await page.evaluate(() => {
    const w = window as unknown as {__walkGame: SampleGame; __seen: Set<string>};
    w.__seen = new Set();
    return window.setInterval(() => {
      const status = w.__walkGame.ui().texts["showcase.bdd.status"];
      if (status) w.__seen.add(status);
    },30);
  });
  await act();
  await text(page,"showcase.bdd.progress",10_000).toContain("4 / 4");
  await text(page,"showcase.bdd.status",10_000).toContain("VERIFIED");
  return page.evaluate(timer => {
    clearInterval(timer);
    return [...(window as unknown as {__seen: Set<string>}).__seen];
  },timer);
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
  await text(page,"showcase.bdd.progress",10_000).toContain("4 / 4");
  await capture("contract-verified");
  await click("showcase.bdd.scenario.2");
  await capture("evidence");
  await click("showcase.gantt");
  await check("showcase.gantt.finish").toContain("W10");
  await click("showcase.gantt.task.2");
  await check("showcase.gantt.detail").toContain("3 weeks of float");
  await check("showcase.gantt.impact").toContain("Finish by W8 to keep launch at W10");
  await click("showcase.gantt.critical");
  await click("showcase.gantt.delay");
  await check("showcase.gantt.finish").toContain("W12");
  await check("showcase.gantt.impact").toContain("Finish moved from W6 to W8");
  await click("showcase.gantt.task.2");
  await check("showcase.gantt.detail").toContain("5 weeks");
  await check("showcase.gantt.impact").toContain("Finish by W10 to keep launch at W12");
  await capture("schedule");
  await click("showcase.architecture");
  // Locked account is still open, so its sequence recovers instead of signing.
  for (const [i,title] of ["Account access","Valid?","Recovery"].entries()) {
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

test("one contract outcome drives every Meridian view", async ({page},info) => {
  test.setTimeout(t(120_000));
  const calls = await boot(page);
  const click = (key: string) => press(page,key);
  const shot = (name: string) => page.screenshot({path:info.outputPath(name+".png")});
  await click("hud.demo");
  await text(page,"showcase.bdd.stamp.0").toBe("PENDING");
  for (const i of [1,2,3]) await text(page,"showcase.bdd.stamp."+i).toBe("EVIDENCE");
  await text(page,"showcase.bdd.dod").toContain("75%");

  await test.step("a locked account denies access in all three diagrams", async () => {
    await click("showcase.bdd.scenario.2");
    await text(page,"showcase.bdd.result").toContain("recovery");
    await click("showcase.architecture");
    await text(page,"demo.arch.trace").toContain("Locked account");
    await text(page,"demo.arch.link").toContain("Affected: Account access and Authentication");
    await text(page,"demo.arch.role.1").toBe("AFFECTED");
    await text(page,"demo.arch.role.3").toBe("AFFECTED");
    await text(page,"demo.arch.role.5").toBe("IDLE");
    await text(page,"demo.arch.detail").toBe("Authentication");
    await shot("locked-archimate");
    await click("demo.arch.tab.1");
    await text(page,"demo.arch.link").toContain("No branch taken. Deny access.");
    await text(page,"demo.arch.detail").toBe("Deny access");
    await shot("locked-bpmn");
    await click("demo.arch.tab.2");
    await text(page,"demo.arch.link").toContain("Token signing suppressed");
    await text(page,"demo.arch.detail").toContain("Recovery");
    // A refusal has two messages. The two signing messages are gone.
    expect((await ui(page)).nodes["demo.arch.item.2"]).toBeUndefined();
    await shot("locked-uml");
  });

  await test.step("three of four holds the quality gate", async () => {
    await click("showcase.gantt");
    await text(page,"showcase.gate").toContain("HELD");
    await text(page,"showcase.pilot").toContain("Quality pending");
    await click("showcase.gantt.task.3");
    await text(page,"showcase.gantt.detail").toContain("75% complete");
    await click("showcase.gantt.delay");
    await text(page,"showcase.gantt.finish").toContain("W12");
    await text(page,"showcase.gate").toContain("HELD   /   3 OF 4");
  });

  await test.step("the staged run releases it in both plans", async () => {
    await click("showcase.bdd");
    const seen = await statuses(page,() => click("showcase.bdd.run"));
    expect(seen).toContain("STATUS:  RUNNING");
    for (const i of [0,1,2,3]) await text(page,"showcase.bdd.stamp."+i).toBe("VERIFIED");
    await text(page,"showcase.bdd.dod").toContain("100%");
    await click("showcase.gantt");
    await text(page,"showcase.gate").toContain("RELEASED   /   4 OF 4");
    await text(page,"showcase.pilot").toContain("PILOT W11   /   Quality cleared");
    await click("showcase.gantt.task.3");
    await text(page,"showcase.gantt.detail").toContain("100% complete");
    await click("showcase.strategy");
    await text(page,"showcase.gate").toContain("RELEASED");
    await click("showcase.strategy.view.1");
    await shot("gate-released");
  });

  await test.step("a valid sign-in restores the signing path", async () => {
    await click("showcase.bdd");
    await click("showcase.bdd.scenario.0");
    await click("showcase.architecture");
    await click("demo.arch.tab.0");
    await text(page,"demo.arch.link").toContain("All services active");
    expect((await ui(page)).nodes["demo.arch.role.1"]).toBeUndefined();
    await click("demo.arch.tab.1");
    await text(page,"demo.arch.detail").toBe("Issue session");
    await click("demo.arch.tab.2");
    await text(page,"demo.arch.detail").toContain("Sign token");
  });

  await test.step("reset restores the contract and leaves the delay alone", async () => {
    await click("showcase.bdd");
    await click("showcase.bdd.scenario.2");
    await click("showcase.bdd.run");
    await text(page,"showcase.bdd.progress").toContain("3 / 4");
    await text(page,"showcase.bdd.stamp.0").toBe("PENDING");
    await text(page,"showcase.bdd.stamp.2").toBe("EVIDENCE");
    await text(page,"showcase.bdd.result").toContain("Pending");
    await click("showcase.gantt");
    await text(page,"showcase.gate").toContain("HELD");
    await text(page,"showcase.gantt.finish").toContain("W12");
    await click("showcase.gantt.delay");
    await text(page,"showcase.gantt.finish").toContain("W10");
    await text(page,"showcase.gate").toContain("HELD");
  });
  expect(calls).toEqual([]);
});

test("the contract board fits the window and keeps keyboard focus", async ({page},info) => {
  test.setTimeout(t(90_000));
  await boot(page);
  await press(page,"hud.demo");
  for (const [width,height] of [[1280,720],[1505,745]]) {
    await page.setViewportSize({width,height});
    await expect.poll(async () => {
      const {nodes} = await ui(page);
      const run = nodes["showcase.bdd.run"], body = nodes["showcase.body"];
      return Boolean(run && body && run[3] >= 44
        && run[1] + run[3] <= body[1] + body[3]
        && run[1] + run[3] > height * 0.85);
    }).toBe(true);
    await page.screenshot({path:info.outputPath(`board-${width}.png`)});
  }
  const focus = async () => (await ui(page)).focus;
  for (let i = 0; i < 40 && await focus() !== "showcase.bdd.step.1"; i++) {
    await page.keyboard.press("Tab");
    await page.waitForTimeout(80);
  }
  expect(await focus()).toBe("showcase.bdd.step.1");
  await page.keyboard.press("Enter");
  await text(page,"showcase.bdd.evidence").toContain("matching sign-in pair");
  await expect.poll(focus).toBe("showcase.bdd.step.1");
});

test("reduced motion takes the contract run straight to its result", async ({page}) => {
  await page.emulateMedia({reducedMotion:"reduce"});
  await boot(page);
  await press(page,"hud.demo");
  const seen = await statuses(page,() => press(page,"showcase.bdd.run"));
  expect(seen).not.toContain("STATUS:  RUNNING");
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
    await tap("showcase.bdd");
    await expect.poll(async () => (await ui(page)).nodes["showcase.bdd.run"]?.[3]).toBeGreaterThanOrEqual(44);
    await tap("showcase.bdd.run");
    await text(page,"showcase.bdd.progress",10_000).toContain("4 / 4");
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
      // A read-less sample is still a known route: a missing one draws the missing notice.
      await expect.poll(async () => (await ui(page)).nodes["dest.demo.missing"]).toBeUndefined();
      expect(calls).toEqual([]);
    });
  }
});

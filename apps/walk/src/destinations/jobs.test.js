import test from "node:test";
import assert from "node:assert/strict";

import { bindingInitial } from "./jobs.js";

test("the Create binding form carries only the job it was opened from", () => {
  assert.deepEqual(bindingInitial("job-1"), { job_id: "job-1" });
});

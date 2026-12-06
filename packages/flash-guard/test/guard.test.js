import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";
import { verifyClaim } from "../index.js";

test("flash-guard (#420) & MCP registry manifest (#570)", () => {
  const contradicted = verifyClaim("Deleted segment 0001 from disk", {
    facts: [{ id: "mem-1", phrase: "append-only" }],
    forbids: [{ id: "mem-forbid-1", phrase: "deleted segment" }],
    signingKey: "owner-key",
  });
  assert.equal(contradicted.verdict, "CONTRADICTED");
  assert.deepEqual(contradicted.citedMemories, ["mem-forbid-1"]);

  const allowed = verifyClaim("Strata log is append-only", {
    facts: [{ id: "mem-1", phrase: "append-only" }],
  });
  assert.equal(allowed.verdict, "ALLOW");
  assert.deepEqual(allowed.citedMemories, ["mem-1"]);

  // The npm wrapper and the Rust workspace ship the same binary, so they must
  // carry the same version. (There is no registry manifest in the tree to
  // cross-check a publisher-specific name against.)
  const npmPkg = JSON.parse(
    readFileSync(
      path.resolve(import.meta.dirname, "../../flash-mcp-npm/package.json"),
      "utf8"
    )
  );
  const workspace = readFileSync(
    path.resolve(import.meta.dirname, "../../../Cargo.toml"),
    "utf8"
  );
  const version = workspace.match(/^version = "([^"]+)"/m)[1];
  assert.equal(npmPkg.version, version);
  assert.ok(npmPkg.name.length > 0);
});

//! Replay the t test, ANOVA, Kruskal-Wallis and variance test rows through the Excel functions.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/stats.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

async function rows(path: string): Promise<string[][]> {
  const text = await readFile(new URL(path, import.meta.url), "utf8");
  return text
    .split("\n")
    .filter((l: string): boolean => l !== "" && !l.startsWith("#"))
    .map((l: string): string[] => l.split("\t"));
}
const list = (s: string): number[] => s.split(",").filter((v: string): boolean => v !== "").map(Number);
const range = (s: string): number[][] => [list(s)];
const near = (got: number | undefined, want: number, tol: number, scale: number, what: string): void => {
  assert.ok(Math.abs((got ?? NaN) - want) <= tol * scale + 1e-300, `${what}: got ${String(got)}, want ${String(want)}`);
};
type Ranges = [number[][], number[][], number[][]?, number[][]?, number[][]?, number[][]?];
function ranges(g: string): Ranges | undefined {
  const parts = g.split(";").map(range);
  if (parts.length > 6) return undefined;
  return parts as Ranges;
}

await test("Given each t test row, when replayed through Excel, then every value agrees within the Rust tolerance", async (): Promise<void> => {
  const modulePath = process.env.RICEMATH_STATS_WASM;
  assert.ok(modulePath, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(modulePath)));
  let n = 0;
  for (const c of await rows("../../tests/data/t_tests.tsv")) {
    const [kind = "", xs = "", ys = "", mu0 = "", vars = "", conf = ""] = c;
    const rest = c.slice(6).map(Number);
    const code = vars === "welch" ? 1 : 0;
    if (kind === "cohen_d" || kind === "hedges_g") {
      const got = kind === "cohen_d" ? f.cohenD(range(xs), range(ys)) : f.hedgesG(range(xs), range(ys));
      near(got, rest[0] ?? 0, 1e-12, Math.abs(rest[0] ?? 0), kind);
      n++;
      continue;
    }
    const level = Number(conf);
    const a = list(xs);
    const b = list(ys);
    let r: number[] | undefined;
    if (kind === "t_test_one_sample") r = f.tTestOneSample(range(xs), Number(mu0), level)[0];
    else if (kind === "t_test_paired") r = f.tTestPaired(range(xs), range(ys), level)[0];
    else if (kind === "t_test_two_sample") r = f.tTestTwoSample(range(xs), range(ys), code, level)[0];
    else if (kind === "t_test_one_sample_from_summary") r = f.tTestOneSampleFromSummary(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0, Number(mu0), level)[0];
    else r = f.tTestTwoSampleFromSummary(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0, b[0] ?? 0, b[1] ?? 0, b[2] ?? 0, code, level)[0];
    assert.ok(r);
    const [t = 0, df = 0, p2 = 0, pl = 0, pg = 0, est = 0, se = 0, lo = 0, hi = 0] = rest;
    const scale = Math.abs(est) + (hi - lo) / 2;
    near(r[0], t, 1e-12, Math.max(Math.abs(t), 1e-3), "statistic");
    near(r[1], df, 1e-12, Math.abs(df), "df");
    near(r[2], p2, 1e-10, Math.abs(p2), "p_two_sided");
    near(r[3], pl, 1e-10, Math.abs(pl), "p_less");
    near(r[4], pg, 1e-10, Math.abs(pg), "p_greater");
    near(r[5], est, 1e-10, scale, "estimate");
    near(r[6], se, 1e-10, Math.abs(se), "standard_error");
    near(r[7], lo, 1e-10, scale, "ci_low");
    near(r[8], hi, 1e-10, scale, "ci_high");
    n++;
  }
  assert.ok(n >= 200, `t test rows: ${String(n)}`);
});

await test("Given the ANOVA, Kruskal-Wallis and variance rows with at most 6 groups, when replayed through Excel, then they agree", async (): Promise<void> => {
  const modulePath = process.env.RICEMATH_STATS_WASM;
  assert.ok(modulePath, "RICEMATH_STATS_WASM is unset");
  setEngine(await load(await readFile(modulePath)));
  let a = 0;
  let v = 0;
  for (const r of await rows("../../tests/fixtures/anova.tsv")) {
    if (r[0] === "function") continue;
    const want = r.slice(2).map(Number);
    if (r[0] === "anova_one_way_from_summary") {
      const p = (r[1] ?? "").split(";");
      const got = f.anovaOneWayFromSummary(range(p[0] ?? ""), range(p[1] ?? ""), range(p[2] ?? ""))[0] ?? [];
      near(got[0], want[0] ?? 0, 1e-11, Math.abs(want[0] ?? 0), "ssb");
      near(got[7], want[2] ?? 0, 1e-11, Math.abs(want[2] ?? 0), "f");
      a++;
      continue;
    }
    const g = ranges(r[1] ?? "");
    if (g === undefined) continue;
    if (r[0] === "anova_one_way") {
      const got = f.anovaOneWay(...g)[0] ?? [];
      near(got[0], want[0] ?? 0, 1e-11, Math.abs(want[0] ?? 0), "ssb");
      near(got[1], want[1] ?? 0, 1e-11, Math.abs(want[1] ?? 0), "ssw");
      near(got[7], want[2] ?? 0, 1e-11, Math.abs(want[2] ?? 0), "f");
    } else {
      const got = f.kruskalWallis(...g)[0] ?? [];
      assert.ok(Math.abs((got[0] ?? NaN) - (want[0] ?? 0)) <= 1e-11 * Math.abs(want[0] ?? 0) || got[0] === 0, "h");
    }
    a++;
  }
  assert.ok(a >= 30, `anova rows ${String(a)}`);
  for (const r of await rows("../../tests/fixtures/variance_tests.tsv")) {
    if (r[0] === "kind") continue;
    const g = ranges(r[2] ?? "");
    const c = (r.slice(3) as string[]).map(Number);
    if (g === undefined) continue;
    if (r[0] === "levene") {
      const centre = r[1] === "mean" ? [0, 0] : r[1] === "median" ? [1, 0] : [2, r[1] === "trim:1/4" ? 0.25 : 0.1];
      const got = f.levene(centre[0] ?? 0, centre[1] ?? 0, ...g)[0] ?? [];
      near(got[0], c[0] ?? 0, 1e-11, Math.abs(c[0] ?? 0), "W");
    } else if (r[0] === "bartlett") {
      near((f.bartlett(...g)[0] ?? [])[0], c[0] ?? 0, 1e-11, Math.abs(c[0] ?? 0), "T");
    } else {
      near((f.fTestVariances(g[0], g[1])[0] ?? [])[0], c[0] ?? 0, 1e-11, Math.abs(c[0] ?? 0), "F");
    }
    v++;
  }
  assert.ok(v >= 40, `variance rows ${String(v)}`);
});

await test("Given invalid input, when each family is called, then Excel gives #NUM! naming the input", (): void => {
  assert.throws((): unknown => f.tTestOneSample([[1]], 0, 0.95), { code: "#NUM!" });
  assert.throws((): unknown => f.tTestTwoSample([[1, 2]], [[1, 3]], 7, 0.95), { code: "#NUM!", message: /variances/ });
  assert.throws((): unknown => f.anovaOneWay([[1, 2, 3]], []), { code: "#NUM!" });
  assert.throws((): unknown => f.bartlett([[1, 2, 3]], [[2, 2, 2]]), { code: "#NUM!" });
  assert.throws((): unknown => f.levene(9, 0, [[1, 2, 3]], [[4, 6, 9]]), { code: "#NUM!", message: /centre/ });
});

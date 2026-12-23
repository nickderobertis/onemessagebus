import { check } from "@onebudgetspec/sdk";
import { root } from "./workflow-graph.mjs";
try {
  const args = process.argv.slice(2);
  // The saved report is what CI's collect-only budget job reads; it is written
  // whatever the verdict, so a failed check's figures are collected too.
  let saveResults;
  if (args[0] === "--save-results") {
    saveResults = args[1];
    if (!saveResults || saveResults.startsWith("-"))
      throw new Error("--save-results needs a report path");
    args.splice(0, 2);
  }
  const result = await check({
    paths: args.length ? args : [".github/budgets.yaml"],
    cwd: root,
    saveResults,
  });
  for (const budget of result.results) {
    console.log(`${budget.id}: ${budget.verdict} (${budget.actual} ${budget.unit})`);
    if (budget.verdict !== "within") {
      console.error(budget.error ?? budget.detail);
      process.exitCode = Math.max(process.exitCode ?? 0, budget.verdict === "error" ? 2 : 1);
    }
  }
} catch (error) {
  console.error(
    `check-budgets: ${error.message}; repair the budgets file or measurement input and rerun`,
  );
  process.exitCode = 2;
}

import { ComparisonPage } from "../../desktop/ui/comparison.ts";
import { formatFor, onShow, tellApp } from "./page.ts";
import type { Results } from "./page.ts";

const page = new ComparisonPage(document.querySelector<HTMLElement>("#comparison")!, { close: () => {}, editVariants: () => tellApp("editVariants") });

onShow((options, t, json) => {
  const { variants }: Results = JSON.parse(json);
  page.open({ modelName: options.modelName, variants, t, format: formatFor(options.locale) });
});

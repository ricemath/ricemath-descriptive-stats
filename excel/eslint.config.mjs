import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const tools =
  process.env.RICEMATH_JS_TOOLS ?? join(process.env.HOME ?? "", ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "node_modules/typescript-eslint/package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");

if (typeof typescript.version !== "string") {
  throw new Error("typescript from RICEMATH_JS_TOOLS has no version");
}

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ["tests/*.ts"],
          defaultProject: "tsconfig.json",
        },
        tsconfigRootDir: root,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);

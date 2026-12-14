import { createRequire } from "node:module";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const tools = process.env["RICEMATH_JS_TOOLS"] ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const here = dirname(fileURLToPath(import.meta.url));
const config = ts.readConfigFile(join(here, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, here);
const program = ts.createProgram(
  [...parsed.fileNames, ...ts.sys.readDirectory(join(here, "tests"), [".ts"])],
  { ...parsed.options, types: ["node"], typeRoots: [join(tools, "node_modules/@types")] },
);

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.ts"],
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: here,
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

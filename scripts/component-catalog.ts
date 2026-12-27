import { parseArgs } from "node:util"
import { componentCatalog } from "../lib/component-catalog"

const { values } = parseArgs({
  options: {
    node: { type: "string" },
    purpose: { type: "string" },
    collection: { type: "string" },
    source: { type: "string" },
    contract: { type: "string" },
  },
})

if (values.node !== undefined && !/^[1-9]\d*$/.test(values.node)) {
  throw new Error("--node must be a positive integer")
}
const rows = componentCatalog({
  ...values,
  node: values.node === undefined ? undefined : Number(values.node),
})
process.stdout.write(JSON.stringify(rows, null, 2) + "\n")

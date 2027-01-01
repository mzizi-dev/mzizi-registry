import * as React from "react"
import { act } from "react"
import { createRoot } from "react-dom/client"
import { describe, expect, it } from "vitest"
import { CurrencyInput } from "@/components/registry/n2-primitives/currency-input"
import { amountText, readAmount } from "@/components/registry/n2-primitives/money"
import { SendMoneyFlow } from "@/components/registry/n2-primitives/send-money-flow"
import { SplitBill } from "@/components/registry/n2-primitives/split-bill"

// The field is typed into one key at a time, as a person does: each key adds to what
// the field shows by then, so a dot that the field drops is lost here too.
function typeInto(node: (amount: number, set: (n: number) => void) => React.ReactElement, keys: string) {
  const seen: number[] = []
  let app: (n: number) => void = () => {}
  function App() {
    const [amount, setAmount] = React.useState(0)
    app = setAmount
    return node(amount, (n) => {
      seen.push(n)
      setAmount(n)
    })
  }
  const host = document.createElement("div")
  document.body.append(host)
  const root = createRoot(host)
  act(() => root.render(<App />))
  const input = () => host.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!
  const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!
  const put = (text: string) =>
    act(() => {
      setValue.call(input(), text)
      input().dispatchEvent(new Event("input", { bubbles: true }))
    })
  put("")
  for (const key of keys) put(input().value + key)
  const result = { shown: input().value, amount: seen.at(-1) }
  act(() => app(70))
  const afterApp = input().value
  act(() => root.unmount())
  host.remove()
  return { ...result, afterApp }
}

const fields = {
  "currency-input": (amount: number, set: (n: number) => void) => (
    <CurrencyInput currency="KES" value={amount} onChange={set} />
  ),
  "send-money-flow": (amount: number, set: (n: number) => void) => (
    <SendMoneyFlow step="amount" currency="KES" amount={amount} onAmountChange={set} />
  ),
  "split-bill, the tip": (amount: number, set: (n: number) => void) => (
    <SplitBill totalAmount={100} currency="KES" participants={[]} tip={amount} onTipChange={set} />
  ),
  "split-bill, a share": (amount: number, set: (n: number) => void) => (
    <SplitBill
      totalAmount={100}
      currency="KES"
      splitType="custom"
      participants={[{ id: "a", name: "Tariro", amount }]}
      onAmountChange={(_, n) => set(n)}
    />
  ),
}

describe("an amount typed one key at a time", () => {
  it.each(Object.entries(fields))("%s keeps the dot and the last zero", (_, field) => {
    expect(typeInto(field, "12.5")).toMatchObject({ shown: "12.5", amount: 12.5 })
    expect(typeInto(field, "12.50")).toMatchObject({ shown: "12.50", amount: 12.5 })
    expect(typeInto(field, "0.05")).toMatchObject({ shown: "0.05", amount: 0.05 })
  })

  it.each(Object.entries(fields))("%s shows an amount that the app sets afterwards", (_, field) => {
    expect(typeInto(field, "12.50").afterApp).toBe("70")
  })

  it("reads one dot, and nothing that is not a digit", () => {
    expect(readAmount("KES 1.2.3")).toEqual({ text: "1.23", amount: 1.23 })
    expect(readAmount("")).toEqual({ text: "", amount: 0 })
    expect(amountText(undefined, 0)).toBe("")
  })
})

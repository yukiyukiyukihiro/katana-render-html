const bunSpyFixture = `import { spyOn } from "bun:test";
function fixture() {
  const spy = spyOn(Bun, "spawn").mockImplementation(() => { throw new Error("fixture"); });
  spy.mockRestore();
}`;

export { bunSpyFixture };

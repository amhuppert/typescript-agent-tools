export function runOutside(f, expected) {
  try { f(); } catch (error) { if (error === expected) return; throw error; }
  throw new Error("missing exception");
}
export function hostRejection(f, expected) {
  return new Promise((resolve, reject) => {
    process.once("unhandledRejection", reason => reason === expected ? resolve() : reject(reason));
    f();
  });
}

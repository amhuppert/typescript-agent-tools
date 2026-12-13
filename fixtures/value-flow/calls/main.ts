const request = {tag: "request"};
const backup = {tag: "backup"};
function relay(
  input: object,
  spare: object,
  absent?: object,
) {
  const kept = input;
  const same = input === spare;
  return kept;
}
const relayed = relay(request, backup);
export {};

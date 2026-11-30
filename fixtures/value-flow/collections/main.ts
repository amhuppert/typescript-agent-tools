import { iterable } from "./outside";
const key = {tag: "key"};
const value = {tag: "value"};
const map = new Map<typeof key, typeof value>();
const set = new Set<typeof value>();
const sameMap = map.set(key, value);
const sameSet = set.add(value);
const retrieved = sameMap.get(key)!;
const fromPairs = new Map([[key, value]]);
const copy = new Map(fromPairs);
const elements = new Set([value]);
const copiedSet = new Set(elements);
const fromCopy = copy.get(key)!;
const fromSet = [...copiedSet][0];
const externalCopy = new Set(iterable(value));
if (!externalCopy.has(value)) throw Error();
for (const item of map) {
  const mapLoop = item[1];
}
const mapSpread = [...map][0][1];
function firstmap<T>(...items: T[]) { return items[0]; }
const mapArgument = firstmap(...map)[1];
const [mapItem] = map;
const mapPattern = mapItem[1];
for (const item of sameSet) {
  const setLoop = item;
}
const setSpread = [...sameSet][0];
function firstset<T>(...items: T[]) { return items[0]; }
const setArgument = firstset(...sameSet);
const [setItem] = sameSet;
const setPattern = setItem;
for (const item of map.values()) {
  const mapValuesLoop = item;
}
const mapValuesSpread = [...map.values()][0];
function firstmapValues<T>(...items: T[]) { return items[0]; }
const mapValuesArgument = firstmapValues(...map.values());
const [mapValuesItem] = map.values();
const mapValuesPattern = mapValuesItem;
for (const item of map.keys()) {
  const mapKeysLoop = item;
}
const mapKeysSpread = [...map.keys()][0];
function firstmapKeys<T>(...items: T[]) { return items[0]; }
const mapKeysArgument = firstmapKeys(...map.keys());
const [mapKeysItem] = map.keys();
const mapKeysPattern = mapKeysItem;
for (const item of map.entries()) {
  const mapEntriesLoop = item[1];
}
const mapEntriesSpread = [...map.entries()][0][1];
function firstmapEntries<T>(...items: T[]) { return items[0]; }
const mapEntriesArgument = firstmapEntries(...map.entries())[1];
const [mapEntriesItem] = map.entries();
const mapEntriesPattern = mapEntriesItem[1];
if (map.size !== 1 || set.size !== 1 || !map.has(key) || !set.has(value)) throw Error();
if (!map.delete(key) || !set.delete(value)) throw Error();
map.set(key, value); set.add(value); map.clear(); set.clear();
if (Number(map.size) || Number(set.size)) throw Error();
const externalMap = new Map(iterable([key, value] as const));
if (externalMap.get(key) !== value) throw Error();

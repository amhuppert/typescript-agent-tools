// narrowTypeByInKeyword's unknown-property branch when getGlobalRecordSymbol
// finds no global Record: the input type is returned.
export {};

export function inNoRecord(value: object) {
    if ("q" in value) return /*#inNoRecord*/value;
}

export function inNoRecordKnown(value: { q: number } | { r: string }) {
    if ("q" in value) return /*#inNoRecordKnown*/value;
}

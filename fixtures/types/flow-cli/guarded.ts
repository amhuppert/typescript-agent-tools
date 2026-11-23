export function read(value: string | number) {
    if (typeof value === "string") {
        return /*#read*/value;
    }
}

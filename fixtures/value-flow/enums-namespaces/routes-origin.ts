const routeOrig = {tag: "routeOrig"};
enum RE { M = (routeOrig as any) }
const routeReplacement = {tag: "routeReplacement"};
(RE as { M: unknown }).M = routeReplacement;
export import routed = RE.M;

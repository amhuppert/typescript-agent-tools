const imported = {tag: "importedMember"};
enum SourceE { O = (imported as any) }
export import importedObj = SourceE.O;

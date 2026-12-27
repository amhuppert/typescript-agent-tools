//! Which token roles, and which member declarations of the binder, a search for
//! a name counts as members of that name. Each has a row, whose outcome is what
//! the search answers.

use super::super::collect::DeclKind;
use super::super::inputs::BindingFiles;
use super::super::member::MemberKind;
use super::ReferenceTokenRole as Role;
use crate::project::Project;
use crate::references::{
    MemberSuggestion, ReferenceAnchor, ReferenceAnswer, ReferenceBaseline, ReferenceCandidate,
    ReferenceQuery, ReferenceRequest, ReferenceSelectionFailure,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A source, `it` unless the row has another name in it, and what a search for
/// the name says of its members.
struct Row {
    /// What declares the symbol that TypeScript 7.0.2 has at the last of the
    /// name's tokens, by `getSymbolAtLocation`, or none.
    native: &'static str,
    source: &'static str,
    name: &'static str,
    /// The roles of the name's tokens, each once.
    roles: &'static [Role],
    /// The members that the binder declares in the source, each kind once.
    declares: &'static [Declares],
    /// The members that the search counts: of each, whether it has a position
    /// that selects it.
    counted: &'static [bool],
}

/// A member declaration of the binder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declares {
    EnumMember,
    Member(MemberKind),
}

const ROLES: usize = 12;

/// The place of `role` among them, so that a new one needs a row.
fn role_index(role: Role) -> usize {
    match role {
        Role::Name => 0,
        Role::MemberName => 1,
        Role::NamespaceName => 2,
        Role::LiteralKey => 3,
        Role::BindingProperty => 4,
        Role::Shorthand => 5,
        Role::ParameterName => 6,
        Role::ParameterPropertyModifier => 7,
        Role::JsxAttribute => 8,
        Role::JsxNamespacedAttribute => 9,
        Role::PrivateName => 10,
        Role::ComputedValue => 11,
    }
}

const KINDS: usize = 11;

/// The place of `declares` among them, so that a new one needs a row.
fn kind_index(declares: Declares) -> usize {
    match declares {
        Declares::EnumMember => 0,
        Declares::Member(MemberKind::Property) => 1,
        Declares::Member(MemberKind::AutoAccessor) => 2,
        Declares::Member(MemberKind::Method) => 3,
        Declares::Member(MemberKind::Getter) => 4,
        Declares::Member(MemberKind::Setter) => 5,
        Declares::Member(MemberKind::ParameterProperty) => 6,
        Declares::Member(MemberKind::Call) => 7,
        Declares::Member(MemberKind::Construct) => 8,
        Declares::Member(MemberKind::Index) => 9,
        Declares::Member(MemberKind::Constructor) => 10,
    }
}

const fn row(
    native: &'static str,
    source: &'static str,
    roles: &'static [Role],
    declares: &'static [Declares],
    counted: &'static [bool],
) -> Row {
    Row {
        native,
        source,
        name: "it",
        roles,
        declares,
        counted,
    }
}

impl Row {
    const fn named(self, name: &'static str) -> Self {
        Self { name, ..self }
    }
}

const PROPERTY: Declares = Declares::Member(MemberKind::Property);
const METHOD: Declares = Declares::Member(MemberKind::Method);
const GETTER: Declares = Declares::Member(MemberKind::Getter);
const SETTER: Declares = Declares::Member(MemberKind::Setter);
const PARAMETER_PROPERTY: Declares = Declares::Member(MemberKind::ParameterProperty);

/// The rows whose native symbol is a member that the search does not count say
/// why.
const TABLE: &[Row] = &[
    // The names that are declared as members.
    row(
        "EnumMember",
        "export enum E { it }",
        &[Role::MemberName],
        &[Declares::EnumMember],
        &[true],
    ),
    row(
        "EnumMember",
        "export enum E { 'it' }",
        &[Role::MemberName],
        &[Declares::EnumMember],
        &[true],
    ),
    row(
        "PropertySignature",
        "export interface I { it: 1 }",
        &[Role::MemberName],
        &[PROPERTY],
        &[true],
    ),
    row(
        "PropertySignature",
        "export type T = { 'it': 1 };",
        &[Role::MemberName],
        &[PROPERTY],
        &[true],
    ),
    row(
        "PropertyDeclaration",
        "export class C { it = 1 }",
        &[Role::MemberName],
        &[PROPERTY],
        &[true],
    ),
    row(
        "PropertyDeclaration",
        "export class C { static it = 1; it = 1 }",
        &[Role::MemberName],
        &[PROPERTY],
        &[true, true],
    ),
    row(
        "PropertyDeclaration",
        "export class C { accessor it = 1 }",
        &[Role::MemberName],
        &[Declares::Member(MemberKind::AutoAccessor)],
        &[true],
    ),
    row(
        "PropertyAssignment",
        "export const o = { it: 1 };",
        &[Role::MemberName],
        &[PROPERTY],
        &[true],
    ),
    row(
        "PropertyAssignment",
        "export const o = { 7: 1 };",
        &[Role::MemberName],
        &[PROPERTY],
        &[true],
    )
    .named("7"),
    // The binder declares a property in an assignment pattern too. The text reads
    // one there, which is no member of the name to look for.
    row(
        "PropertyAssignment",
        "let a = 0;\n({ it: a } = { x: 1 } as any);\nexport {};",
        &[Role::MemberName],
        &[PROPERTY],
        &[],
    ),
    row(
        "MethodSignature",
        "export interface I { it(): void }",
        &[Role::MemberName],
        &[METHOD],
        &[true],
    ),
    row(
        "MethodDeclaration",
        "export class C { it() {} }",
        &[Role::MemberName],
        &[METHOD],
        &[true],
    ),
    row(
        "MethodDeclaration",
        "export const o = { it() {} };",
        &[Role::MemberName],
        &[METHOD],
        &[true],
    ),
    row(
        "GetAccessor",
        "export class C { get it() { return 1; } }",
        &[Role::MemberName],
        &[GETTER],
        &[true],
    ),
    row(
        "SetAccessor",
        "export class C { set it(v: number) {} }",
        &[Role::MemberName],
        &[SETTER],
        &[true],
    ),
    row(
        "GetAccessor, SetAccessor",
        "export class C { get it() { return 1; } set it(v) {} }",
        &[Role::MemberName],
        &[GETTER, SETTER],
        &[true],
    ),
    row(
        "PropertyDeclaration",
        "export class C { #it = 1; m() { return this.#it; } }",
        &[Role::PrivateName],
        &[PROPERTY, METHOD],
        &[true],
    )
    .named("#it"),
    row(
        "PropertyDeclaration",
        "export class C { ['it'] = 1 }",
        &[Role::LiteralKey],
        &[PROPERTY],
        &[true],
    ),
    row(
        "PropertyAssignment",
        "export const o = { [`it`]: 1 };",
        &[Role::LiteralKey],
        &[PROPERTY],
        &[true],
    ),
    row(
        "Parameter",
        "export class C { constructor(public it: string) {} }",
        &[Role::ParameterName, Role::ParameterPropertyModifier],
        &[
            PARAMETER_PROPERTY,
            Declares::Member(MemberKind::Constructor),
        ],
        &[true],
    ),
    // Its name is a use of its value, so no position on it selects it.
    row(
        "ShorthandPropertyAssignment",
        "const it = 1;\nexport const o = { it };",
        &[Role::Name, Role::Shorthand],
        &[PROPERTY],
        &[false],
    ),
    row(
        "ShorthandPropertyAssignment",
        "let it = 0;\n({ it } = { x: 1 } as any);\nexport {};",
        &[Role::Name, Role::Shorthand],
        &[PROPERTY],
        &[],
    ),
    // The names that read a member, or belong to something else in one.
    row(
        "PropertySignature",
        "export type T = { it: 1 }['it'];",
        &[Role::MemberName, Role::LiteralKey],
        &[PROPERTY],
        &[true],
    ),
    row(
        "none",
        "declare const o: any;\nexport const a = o['it'];",
        &[Role::LiteralKey],
        &[],
        &[],
    ),
    row(
        "none",
        "declare const o: any;\nexport const a = o.it;",
        &[Role::Name],
        &[],
        &[],
    ),
    row(
        "none",
        "declare const o: any;\nexport const { it: a } = o;",
        &[Role::BindingProperty],
        &[],
        &[],
    ),
    row(
        "BindingElement",
        "declare const o: any;\nexport const { ['it']: a } = o;",
        &[Role::LiteralKey],
        &[],
        &[],
    ),
    row(
        "VariableDeclaration",
        "const it = 'a';\nexport const o = { [it]: 1 };",
        &[Role::Name, Role::ComputedValue],
        &[PROPERTY],
        &[],
    ),
    row(
        "none",
        "export type T = [it: string];",
        &[Role::Name],
        &[],
        &[],
    ),
    row(
        "Parameter",
        "export interface I { (it: string): void }",
        &[Role::Name],
        &[Declares::Member(MemberKind::Call)],
        &[],
    ),
    row(
        "Parameter",
        "export interface I { new (it: string): I }",
        &[Role::Name],
        &[Declares::Member(MemberKind::Construct)],
        &[],
    ),
    row(
        "Parameter",
        "export interface I { [it: string]: 1 }",
        &[Role::Name],
        &[Declares::Member(MemberKind::Index)],
        &[],
    ),
    row(
        "Parameter",
        "export class C { constructor(it: string) {} }",
        &[Role::Name],
        &[Declares::Member(MemberKind::Constructor)],
        &[],
    ),
    row(
        "TypeParameter",
        "export type T = { [it in 'a']: it };",
        &[Role::Name],
        &[],
        &[],
    ),
    row(
        "ModuleDeclaration",
        "export namespace it { export const a = 1; }",
        &[Role::NamespaceName],
        &[],
        &[],
    ),
    // The members that are not counted: the binder has none of them, so none
    // could be searched.
    row(
        "BinaryExpression",
        "export function f() {}\nf.it = 1;",
        &[Role::Name],
        &[],
        &[],
    ),
    row(
        "BinaryExpression",
        "export function f() {}\nf['it'] = 1;",
        &[Role::LiteralKey],
        &[],
        &[],
    ),
    row(
        "JsxAttribute",
        "declare const A: any;\nexport const e = <A it='x' />;",
        &[Role::JsxAttribute],
        &[],
        &[],
    ),
    row(
        "JsxAttribute",
        "declare const A: any;\nexport const e = <A it:x='x' />;",
        &[Role::JsxNamespacedAttribute],
        &[],
        &[],
    )
    .named("it:x"),
    // No token is spelled as the member is named.
    row(
        "none",
        "export const o = { [-7]: 1 };",
        &[],
        &[PROPERTY],
        &[],
    )
    .named("-7"),
    row(
        "none",
        "const key = 'it';\nexport const o = { [key]: 1 };",
        &[],
        &[PROPERTY],
        &[],
    ),
    row("none", "export type T = { [K in 'it']: K };", &[], &[], &[]),
];

struct Loaded {
    project: Project,
    directory: PathBuf,
}

impl Drop for Loaded {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.directory).unwrap();
    }
}

fn load(files: &[(&str, &str)]) -> Loaded {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let directory = std::env::temp_dir().join(format!(
        "tsparse-reference-roles-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let config = r#"{"compilerOptions": {"noLib": true, "types": [], "strict": true, "target": "esnext", "module": "esnext", "moduleResolution": "bundler", "jsx": "preserve", "resolveJsonModule": true}, "include": ["*.tsx"]}"#;
    for (name, text) in [("tsconfig.json", config)].iter().chain(files) {
        std::fs::write(directory.join(name), text).unwrap();
    }
    let project = Project::load(&directory.join("tsconfig.json")).unwrap();
    Loaded { project, directory }
}

fn searched(project: &Project, query: ReferenceQuery) -> ReferenceAnswer {
    let filters = Default::default();
    project
        .references(ReferenceRequest { query, filters })
        .unwrap()
}

/// The members that a search for `name` counts, by the position that selects
/// each, if one does.
fn counted(project: &Project, name: &str) -> Vec<Option<ReferenceAnchor>> {
    let query = ReferenceQuery::Name {
        name: name.into(),
        file: None,
    };
    let suggested = |members: Vec<MemberSuggestion>| members.into_iter().map(|one| one.search);
    match searched(project, query) {
        ReferenceAnswer::Selected(found) => match found.selected_member {
            // The one member of that name, which the search answered.
            Some(member) => vec![member.search],
            None => suggested(found.unsearched_members.selectors).collect(),
        },
        ReferenceAnswer::Unselected(failure) => match failure.outcome {
            ReferenceSelectionFailure::NotFound {
                unsearched_members, ..
            } => suggested(unsearched_members.selectors).collect(),
            ReferenceSelectionFailure::Ambiguous { candidates } => candidates
                .into_iter()
                .map(|one: ReferenceCandidate| one.anchor)
                .collect(),
        },
    }
}

/// Every role and every kind of member declaration has a row, and the search
/// counts the members that the row says, each with the position that selects
/// it: a search there finds a declaration of that name.
#[test]
fn a_search_counts_the_members_that_the_binder_declares() {
    let mut roles = [false; ROLES];
    let mut kinds = [false; KINDS];
    let mut wrong: Vec<String> = Vec::new();
    for row in TABLE {
        let case = format!("{} ({}): {}", row.name, row.native, row.source);
        let loaded = load(&[("a.tsx", row.source)]);
        let project = &loaded.project;
        let bindings = &project.bindings;
        let file = project.sources.ids().next().unwrap();
        let mut found: Vec<Role> = Vec::new();
        for token in bindings.reference_tokens(row.name, None).iter() {
            let super::ReferenceTokenSource::Syntax(syntax) =
                bindings.reference_token_facts(token).source
            else {
                unreachable!("a source file has syntax")
            };
            roles[role_index(syntax.role)] = true;
            if !found.contains(&syntax.role) {
                found.push(syntax.role);
            }
        }
        found.sort_by_key(|role| row.roles.iter().position(|known| known == role));
        let mut declares: Vec<Declares> = Vec::new();
        for declaration in BindingFiles::Retained(bindings).file(file).decls() {
            let kind = match declaration.kind {
                DeclKind::EnumMember => Declares::EnumMember,
                DeclKind::Member(kind) => Declares::Member(kind),
                _ => continue,
            };
            kinds[kind_index(kind)] = true;
            if !declares.contains(&kind) {
                declares.push(kind);
            }
        }
        declares.sort_by_key(|kind| row.declares.iter().position(|known| known == kind));
        let members = counted(project, row.name);
        let searchable: Vec<bool> = members.iter().map(Option::is_some).collect();
        let has = (&found[..], &declares[..], &searchable[..]);
        if has != (row.roles, row.declares, row.counted) {
            wrong.push(format!("{case}\n  has {has:?}"));
        }
        for anchor in members.into_iter().flatten() {
            finds_a_member(&loaded, row.name, anchor, &case);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(roles, [true; ROLES]);
    assert_eq!(kinds, [true; KINDS]);
    // A key of a JSON file has a token of its own, and no role.
    let loaded = load(&[
        (
            "a.tsx",
            "import data from './data.json';\nexport const a = data;",
        ),
        ("data.json", r#"{"it": 1}"#),
    ]);
    let members = counted(&loaded.project, "it");
    let [Some(anchor)] = &members[..] else {
        panic!("{members:?}");
    };
    finds_a_member(&loaded, "it", anchor.clone(), "JSON");
}

/// A search at `anchor` finds one member, declared with the name.
fn finds_a_member(loaded: &Loaded, name: &str, anchor: ReferenceAnchor, case: &str) {
    let query = ReferenceQuery::At {
        file: loaded.directory.join(anchor.file),
        position: anchor.position,
    };
    let ReferenceAnswer::Selected(found) = searched(&loaded.project, query) else {
        panic!("{case}");
    };
    assert_eq!(found.coverage.baseline, ReferenceBaseline::Member, "{case}");
    let [group] = &found.groups[..] else {
        panic!("{case}: {found:?}");
    };
    let names: Vec<&str> = group.declarations.iter().map(|one| &*one.name).collect();
    assert!(names.contains(&name), "{case}: {names:?}");
}

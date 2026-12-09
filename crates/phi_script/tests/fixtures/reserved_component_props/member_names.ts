import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const path = fileURLToPath(new URL('../../../../../sdk/scene/Component.ts', import.meta.url));
const source = ts.createSourceFile(path, readFileSync(path, 'utf8'), ts.ScriptTarget.ESNext, true);
const component = source.statements.find(
  (statement): statement is ts.ClassDeclaration =>
    ts.isClassDeclaration(statement) && statement.name?.text === 'Component',
);
if (!component) throw new Error('Component declaration not found.');

// Optional hooks are erased from the JavaScript prototype. The declaration also has those names.
const names = new Set(['constructor', '__proto__']);
for (const member of component.members) {
  if (
    ts.canHaveModifiers(member) &&
    ts.getModifiers(member)?.some((modifier) => modifier.kind === ts.SyntaxKind.StaticKeyword)
  ) {
    continue;
  }
  if (member.name && (ts.isIdentifier(member.name) || ts.isStringLiteral(member.name))) {
    names.add(member.name.text);
  }
}
console.log(JSON.stringify([...names].sort()));

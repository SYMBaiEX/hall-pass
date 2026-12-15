(() => {
  const options = { strict: true, noLib: true, skipLibCheck: true, target: ts.ScriptTarget.ES2020, types: [] };
  const files = {
    "main.ts": lesson,
    "global.d.ts": library + "\ndeclare const console: { log(...args: any[]): void };"
  };
  let output = "";
  const host = {
    getSourceFile: name => files[name] != null ? ts.createSourceFile(name, files[name], options.target) : undefined,
    getDefaultLibFileName: () => "global.d.ts",
    writeFile: (_, content) => { output = content; },
    getCurrentDirectory: () => "", getDirectories: () => [],
    fileExists: n => n in files, readFile: n => files[n],
    getCanonicalFileName: n => n, useCaseSensitiveFileNames: () => true, getNewLine: () => "\n",
  };
  const program = ts.createProgram(Object.keys(files), options, host);
  const errors = [...program.getSyntacticDiagnostics(), ...program.getSemanticDiagnostics()];
  if (errors.length) throw Error(ts.formatDiagnostics(errors.slice(0, 6), host));
  program.emit();
  return output;
})()

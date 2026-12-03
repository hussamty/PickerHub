// What every page of the interface starts with.
// QA builds (cargo feature `qa`) load the test hooks; every Content-Security-Policy refusal from
// the first moment on is kept for their sweep.
export function watchForQa() {
  const qa = (window as unknown as { __PICKERHUB_QA__?: boolean }).__PICKERHUB_QA__ || import.meta.env.DEV;
  if (!qa) return;
  const violations: string[] = [];
  document.addEventListener("securitypolicyviolation", (e) =>
    violations.push(`${e.effectiveDirective} ${e.blockedURI || "inline"} ${e.sourceFile ? e.sourceFile.split("/").pop() + ":" + e.lineNumber : ""}`.trim()),
  );
  void import("./qa").then((m) => m.install(violations));
}

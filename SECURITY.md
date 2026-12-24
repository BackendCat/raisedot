# Security

## What counts

raisedot is a library for drawing in a terminal. It reads no files and opens no connection. A report is wanted for:

- a promise of the README that does not hold in a proved build: a call that panics, reads or writes outside its canvas, or
  gives different dots than its clause says;
- a theorem in `lemmas/` that is stated so that it is empty, or proved from an axiom;
- a build rule that turns proofs off without saying so.

A problem in Rattle's compiler or in AnTT belongs to [Rattle](https://github.com/anthropics/rattle). In a build without
proofs, `push_row` with a row that does not exist reads other memory; the README says so, and it is not a vulnerability.

## How to report

Use "Report a vulnerability" on the Security tab of the repository, which is private. Please do not open a public issue
before there is a fix. Say the version, the program or the clause, and what you saw.

Only the latest version is maintained.

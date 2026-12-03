---
title: "What is a document attached to an interview answer: which formats and sizes, where is it kept, is it read by the model, and is it scanned?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/interview.frag.html
  - crates/observatory-server/src/http.rs
  - crates/observatory-cli/templates/compose.yaml
  - https://nsh.dev/llms.txt
related:
  - "[[interviews]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
  - "[[what-to-report-to-nsh]]"
  - "[[keys-and-sign-in]]"
  - "[[interview-question-sets-draft]]"
tags:
  - interviews
  - documents
  - phase-4
---

## Question

1. Which formats may a person attach, and how large?
2. Where are a document's bytes kept: in the database, or in a folder on the server?
3. Is the document's text sent to the model, or only read on the server?
4. Is a document scanned, and for what?
5. If NSH cannot let a person choose a file, does J7 wait?

## Why it matters

### What is decided

- O7: "Type, attach documents, import people from the directory."
- J7 (P1): "Attach documents to an answer and flag facts found only there."
- The rule: "A fact found only in an attached document is flagged, and the person keeps it or leaves it out."
- The prototype's samples: a policy of 3 pages as a PDF, a procedure of 6 pages as a Word file. Sample data.

### What the code and NSH imply

- Every route sets its own body limit (`src/http.rs`); today's largest are a few kilobytes. A document's route would be the first of megabytes.
- The server's container has a read-only file system ([[keys-and-sign-in]], fact 5); a folder for documents is a new volume in the install's container file.
- NSH's documentation, read on 2026-12-02, documents no file picker and no drag and drop. Step A1 of [[interviews]] tries it in 0.7.2.
- No crate for reading PDF or Word text is in the workspace. Step A1 checks candidates against the licence rules. Parsing a file a person sent is a known source of faults; it runs in a task with a time limit and a size limit.

### 1. Formats and size

| Option | Cost or risk |
| --- | --- |
| A. Plain text and PDF with text in it, up to 10 MB and 50 pages | One reader to trust. Word files must be saved as PDF first |
| B. A, and Word (.docx) | The common office format; a second reader |
| C. Also spreadsheets (a staff list, a list of systems) | Useful for C3, C4 and C6 of the draft sets. Rows and columns read worse as facts |

A scanned PDF has no text. Reading it needs recognition of characters, which the plan does not include: such a file is refused with a sentence that says to attach a version with text, or to type the answer.

### 2. Where the bytes are kept

| Option | Cost or risk |
| --- | --- |
| A. In the database | One place to back up and to protect; rights as for answers. A large table |
| B. In a volume of the install, with the digest in the database | A smaller database. A second place to back up, protect and clean at a removal |
| C. Keep only the text read out of it, and drop the bytes | Least to keep. The source of a fact then shows text, not the page as the person saw it |

### 3. Sent to the model

| Option | Cost or risk |
| --- | --- |
| A. The text read out on the server is sent with the answer | The model reads only text; the server controls what goes |
| B. The file itself is sent, for providers that read files | Better reading of tables and layouts. The whole file leaves; not every compatible service takes files |
| C. Not sent: the person picks passages to send | Least leaves. More work for the person |

### 4. Scanning

The server never opens a document with another program and never runs anything in it. A scan for malware protects people who download the document again later. The plan proposes no scanner in the first release, and that a document is never offered for download: it is shown as its text, with its pages.

### 5. Without a file picker

J7 is P1. If A1 finds no way, the phase ships without attaching, and the questions that take a document say "paste the text of the document" instead, until NSH offers a picker ([[what-to-report-to-nsh]]).

### Claude's recommendation

1: B, with C later. 2: A. 3: A. 4: as proposed. 5: as said. These are Claude's; Q decides.

### What it blocks

C2 and F1 of [[interviews]].

## Answer

Not answered.

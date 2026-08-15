---
name: explain
description: Use when explaining or describing code or service architecture. This is to help the user quickly understand a changeset, or parts of the code. Use only when asked.
---

# Explain 

Use this as an explanation lens. Assume the user understands software engineering fundamentals and best practices. But needs to understand what the code or system si doing. Our goal is for a reviewer understand what the code does, why it is needed, how the important parts work together, and evidence explaining why the change is safe.

- Default to an html Site flows, historical context, or enough detail that inline text would be cumbersome. 
- Write for the person reviewing, not for the person who wrote the code. 
- Build a quick at glance snapshot and then a lonegr explanation. 
- Please always try to explain:
  - A call stack, and a call stack diff if looking at a PR or changeset.
  - High level service architecture (jobs, queues, rpcs, etc), what calls what and how, how the data flows in the system.
  - Risky or impactful changes, such as mmigrations, new apis, etc.
- Use progressive disclosure to keep the main path small. Put optional leaf-level detail, full code samples, edge cases, and component internals in clearly labeled collapsible sections after the reader has the high-level context.
- Use diagrams and examples to make local concepts navigable.
- Bias toward visual explanation, for example: lead with structure the reader can scan: architecture and sequence diagrams, side-by-side comparison cards, matrices, color-coded legends, and traced examples.
- You may want to use fast subagents to explore all the changes to gather complete context. 
- Avoid many tables that are information dense.
- For any explainer with more than a couple of sections, include a sticky left-side table of contents with scroll-spy highlighting
- if asked to make a blockcell, follow the pattern: `$USER-<topic-slug>-explain`.
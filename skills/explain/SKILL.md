---
name: explain
description: Use when explaining or describing code or service architecture. This is to help the user quickly understand a changeset, or parts of the code. Use only when asked.
---

# Explain 

Goal is to explain this repo or problem simply, visually and without a lot of text. Assume the user understands software engineering fundamentals and best practices. Goal is for a user understand what this does, why it is needed, and how the parts work together. Aim for high density information sharing. Use common ways to visualize this.

- Use the smallest format that explains the question clearly: concise prose, a diagram, or an interactive artifact when interaction adds value. Do not build a site for a question a short answer can resolve.
- Use diagrams and examples to make local concepts navigable.
- Bias toward visual explanation, for example: sequence diagrams, 4-box grids, class diagrams, phase diagrams, side-by-side comparison cards, matrices, color-coded legends, and other information visualization technicals. Be creative and visual.
- For a service or a changeset, these views usually help most. Include the ones that answer the question:
  - A call stack and sequence diagram.
  - High level service architecture (jobs, queues, rpcs, etc)
  - What calls what and how, how the data flows in the system.
- Use and appendix section to the main content small. Put optional full code samples, edge cases, and component internals in clearly labeled collapsible sections after the reader has the high-level context.
- You may want to use fast subagents to explore all the changes to gather complete context. 
- Avoid many tables that are information dense.

If you're asked to explain a PR, please include:
- Include a cisual representation of the call stack diff
- Risky or impactful changes, such as mmigrations, new apis, etc.

If asked to make a blockcell, follow the Blockcell naming rule in the global instructions and end the name with `-explain`.
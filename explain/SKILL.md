---
name: explain
description: Use when explaining or describing code or service architecture. This is to help the user quickly understand a changeset, or parts of the code. Use only when asked.
---

# Explain 

Goal is to explain this repo or problem simply, visually and without a lot of text. Please use principles of information Assume the user understands software engineering fundamentals and best practices. Goal is for a user understand what this does, why it is needed, and how the parts work together. Aim for high density information sharing. Use common ways to visualize this.

Some guidance:
- Default to an html site.
- Bias toward visual explanation, for example: sequence diagrams, side-by-side comparison cards, matrices, color-coded legends, and other information visualization technicals. Be creative and visual.
- Use diagrams and examples to make local concepts navigable.
- Limit the number of words you use, prefer infographics and diagrams to explain the problem or code.

If you're asked to explain a repository:
- Include a call stack and sequence diagram.
- High level service architecture (jobs, queues, rpcs, etc)
- What calls what and how, how the data flows in the system.
- You may want to use fast subagents to explore all the changes to gather complete context. 
- Avoid many tables that are information dense.

If you're asked to explain a PR, please include:
- Include a cisual representation of the call stack diff
- Risky or impactful changes, such as mmigrations, new apis, etc.

If asked to make a blockcell, follow the pattern: `$USER-<topic-slug>-explain`. Use and appendix section to the main content small. Put optional full code samples, edge cases, and component internals in clearly labeled collapsible sections after the reader has the high-level context.
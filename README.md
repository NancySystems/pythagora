<h1 align="center">Pythagora - AI Full-Stack App Builder for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6366f1?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Pythagora, AI app builder, chat driven development, automated testing, Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pythagora on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://nancysystems.github.io/pythagora/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance Laravel developer who has shipped internal tools and small client portals with Pythagora for about eight months. Most of the work is CRUD apps, dashboards, and booking flows built from written specs rather than existing codebases.

## Opening question

> Q: What does a normal working day with Pythagora actually look like?

The day starts in the chat pane, describing the next slice of the app in plain English. Pythagora writes the code, then its own test run tells me whether the slice holds. I spend most of my time reading diffs and rejecting changes rather than typing routes.

## On the workflow

> Q: How do you kick off a new project?
​
I write the spec as a stack of one-paragraph user stories, then let Pythagora scaffold the whole thing in one go. I keep the first prompt narrow: one entity, one screen, one action. Bigger first prompts produce a codebase I have to untangle before I can trust it.

> Q: What does the middle of a session look like?

Short prompts, frequent runs. I ask for one change, watch the automated tests execute, and read the diff before accepting. When a test fails I paste the error back into the chat instead of fixing it by hand. Pythagora generally corrects its own mistake on the second pass.

> Q: How do you finish and hand something over?

I ask Pythagora to walk the test suite one more time, then export the project to a Git remote and deploy from there. The generated code is ordinary framework code, so handover is a repository plus a README, not a lock-in story.

## Hot takes

| Topic | Hot take |
|---|---|
| Prompt size | Small prompts win, always |
| Test suite | Worth reading before trusting |
| Chat history | Prune it weekly |
| Generated code | Review every diff |
| Scaffolding | Overrated for tiny apps |

## Closing question

> Q: What would you tell someone starting with Pythagora today?

> Q: What would you tell someone starting with Pythagora today?

Adopt the habit of running the tests after every single prompt, even the trivial ones. It feels slow for the first week and then it becomes the thing that lets you accept generated code without reading all of it. Leave the test settings at defaults.

## Notes

Pythagora is a product of its respective vendor. Windows is a trademark of Microsoft Corporation. This page is an independent write-up and is not affiliated with or endorsed by the Pythagora team.

<!-- m:fec9d663fd -->


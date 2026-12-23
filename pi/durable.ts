// The `pi` command reads ~/.pi/agent/AGENTS.md itself. Buzz's Pi agents run on
// Pi durable, which reads no instruction files, so this adds the same file to
// their system prompt.
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { defineExtension, section } from "@earendil-works/pi-durable";

const piFolder = process.env.PI_CODING_AGENT_DIR ?? join(homedir(), ".pi", "agent");
const guidancePath = join(piFolder, "AGENTS.md");

// Pi durable renders a section for each request, so an edit to the file reaches
// open conversations without a Buzz restart. It leaves out an undefined section.
function readGuidance(): string | undefined {
  if (!existsSync(guidancePath)) return undefined;
  return readFileSync(guidancePath, "utf8");
}

export default () => ({
  extensions: [
    defineExtension({
      name: "wa-guidance",
      sections: [section("global-instructions", readGuidance)],
    }),
  ],
});

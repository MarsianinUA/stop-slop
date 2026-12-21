// @path src/notes/add-note.tool.ts
declare function Tool(spec: object): ClassDecorator;
declare function text(options: { max: number }): object;

const MAX_LENGTH = 100; // expect: no-constant-in-class-file
const TOOL_NAME = 'add_note'; // expect: no-constant-in-class-file
const noteSchema = text({ max: MAX_LENGTH });
const authorSchema = text({ max: 20 }); // expect: no-constant-in-class-file

@Tool({ name: TOOL_NAME, input: noteSchema })
export class AddNoteTool {
  readonly author = authorSchema;
}

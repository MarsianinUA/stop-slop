// @path src/notes/add-note.tool.ts
declare function Tool(spec: object): ClassDecorator;
declare function Arg(schema: object): ParameterDecorator;
declare function text(options: { max: number }): object;

const noteSchema = text({ max: 100 });
const inputSchema = { note: noteSchema };
export const TOOL_SPEC = { name: 'add_note', input: inputSchema };
const authorSchema = text({ max: 20 });

@Tool(TOOL_SPEC)
export class AddNoteTool {
  run(@Arg(authorSchema) author: string): string {
    return author;
  }
}

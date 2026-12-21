// @path src/notes/notes.module.ts
declare function Module(metadata: object): ClassDecorator;

const NOTES_TOKEN = Symbol('NOTES_TOKEN'); // expect: no-constant-in-class-file
const notesProvider = { provide: NOTES_TOKEN, useValue: [] }; // expect: no-constant-in-class-file

@Module({ providers: [notesProvider] })
export class NotesModule {}

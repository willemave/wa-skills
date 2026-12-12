// Runs inside `osascript -l JavaScript`. Reads one JSON request from stdin and prints one JSON reply.
// Notes has no public framework; its scripting dictionary is the supported way to read and write notes.
// The request comes on stdin because note HTML (with inline images) can exceed the argument limit.
function run() {
  ObjC.import("Foundation");
  const input = $.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile;
  const request = JSON.parse($.NSString.alloc.initWithDataEncoding(input, $.NSUTF8StringEncoding).js);
  const Notes = Application("Notes");

  function folders() {
    const result = [];
    for (const account of Notes.accounts()) {
      const ids = account.folders.id();
      const names = account.folders.name();
      ids.forEach((id, index) => result.push({ id, name: names[index], account: account.name() }));
    }
    return result;
  }

  // Bulk property reads: one Apple Event per property per folder, so 2,000 notes take a few seconds.
  function notes(withText) {
    const result = [];
    for (const folder of folders()) {
      const list = Notes.folders.byId(folder.id).notes;
      const ids = list.id();
      const names = list.name();
      const created = list.creationDate();
      const modified = list.modificationDate();
      const text = withText ? list.plaintext() : null;
      ids.forEach((id, index) => result.push({
        id, name: names[index], folder: folder.name, folder_id: folder.id,
        created: created[index], modified: modified[index], text: text?.[index],
      }));
    }
    return result;
  }

  function note(id) {
    const found = Notes.notes.byId(id);
    if (!found.exists()) throw new Error(`No note with id ${id}`);
    return found;
  }

  function details(found) {
    const locked = found.passwordProtected();
    return {
      id: found.id(), name: found.name(), folder: found.container().name(), created: found.creationDate(),
      modified: found.modificationDate(), attachments: found.attachments.length, locked,
      html: locked ? null : found.body(), text: locked ? null : found.plaintext(),
    };
  }

  const operations = {
    folders: () => folders(),
    notes: () => notes(request.text),
    get: () => details(note(request.id)),
    create: () => {
      const created = Notes.Note({ body: request.html });
      Notes.folders.byId(request.folder).notes.push(created);
      return details(created);
    },
    set: () => {
      const found = note(request.id);
      found.body = request.html;
      return details(found);
    },
    move: () => {
      // A move to another account gives the note a new id, so report the id that was moved.
      Notes.move(note(request.id), { to: Notes.folders.byId(request.folder) });
      return { moved: request.id };
    },
    delete: () => {
      Notes.delete(note(request.id));
      return { deleted: request.id };
    },
  };
  return JSON.stringify(operations[request.op]());
}

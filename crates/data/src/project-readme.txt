This folder is a project of the program "landsurvey".

  project.db    records, actions and the links between them: an SQLite 3 database
  files/        every file that was brought in, named by the SHA-256 of its content;
                the first two digits of that name are the folder

  local.json    only when large files stay outside the project: where they lie on this
                computer. No export and no copy made by the program holds it.
                Take it out before you pass the folder itself on.

Keep the folder together. To copy it while the program runs, use the program:
beside project.db there can be project.db-wal and project.db-shm, and the newest
work may still be in them.

HOW TO READ IT WITHOUT THE PROGRAM
Any tool for SQLite opens project.db. All texts are UTF-8.

  record   one version of one thing. point-12.2 has kind "point", number 12, version 2.
           "body" is JSON. "action" is the number of the action that wrote it.
           "withdrawn" 1 says that the thing is no longer valid.
  action   one run of one command: who, when, why and with what request ("body", JSON).
           "last" is the highest "sequence" of a record up to the end of the action.
  input    what was made from what. "owner" is the "sequence" of a record or, below zero,
           the number of an action. "record" is the "sequence" of the record it used.
           A record without inputs was made from the inputs of its action.

Nothing in these three tables is ever changed or deleted. A correction is a new version.

The tables whose names begin with "index_" only help to search. They repeat what the
records say, and the program builds them again when they are missing.

HOW TO CHECK IT WITHOUT THE PROGRAM
"hash" is the SHA-256 of these lines. Each ends with one line feed (byte 10), only the
last one, the body as it is stored, does not.

  of a record:                       of an action:
    landsurvey-record/1                landsurvey-action/1
    record point-12.2                  action 7
    action 7                           previous <hash of action 6; 64 zeros for action 1>
    form 1                             input point-3.1 <role>    (one line for each)
    withdrawn     (only if it is)      record point-12.2 <hash>  (one line for each)
    input point-3.1 <role>             body
    body                               <body>
    <body>

Hashes in the lines are written with 64 lower case hexadecimal digits.

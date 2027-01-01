//! Which outgoing requests put commits on a branch (#4607).
//!
//! [`in_request`] and [`in_tool`] are the one place that recognises such a request, whatever carries
//! it: GitHub's REST and GraphQL APIs, the coding gateway's operations, or a tool that says in its
//! name or arguments that it merges or writes. Only a merge that carries its head in `sha` can be
//! pinned; every other one is refused by name where it reaches something protected.
//!
//! Recognition reads the request as it is sent: its method and address, the documents in it, and the
//! name and arguments of a tool.

use std::collections::HashSet;
use std::str::Chars;

use serde_json::{Map, Value};
use url::Url;

/// One merge-like operation inside an outgoing request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Found {
    /// What a refusal calls it.
    pub name: String,
    /// The repository it names, as `owner/name` where the request carries one.
    pub repo: Option<String>,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// The merge of one pull request; the object at `pointer` pins it with `sha`.
    Pull { number: u64, pointer: String },
    /// A merge, or its queueing, that cannot be pinned to a head.
    Unpinned,
    /// A commit or ref written straight to a branch.
    Branch {
        /// The branches the request names; empty means the repository's default branch.
        branches: Vec<String>,
        /// The files it changes, where the request says so.
        paths: Option<Vec<String>>,
    },
    /// A call nobody knows, to a server that is GitHub's: what it names decides.
    Unclear {
        /// The branches it names.
        branches: Vec<String>,
        /// Every text it carries.
        texts: Vec<String>,
    },
}

/// Whose the server of a tool says it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Host {
    GitHub,
    /// Another git host, which holds none of the repositories a gate set can protect.
    Other,
    Unknown,
}

impl Host {
    /// Read from the server's registered name and address. A name can say that a server is GitHub's;
    /// only an address can say that it is not.
    fn of(server: &str) -> Host {
        let address = server
            .rsplit(' ')
            .next()
            .and_then(|url| Url::parse(url).ok());
        if server.to_ascii_lowercase().contains("github") {
            Host::GitHub
        } else if address.is_some_and(|url| Host::is_other(&url)) {
            Host::Other
        } else {
            Host::Unknown
        }
    }

    fn is_other(url: &Url) -> bool {
        url.host_str().is_some_and(|host| {
            host.split(['.', '-'])
                .any(|word| ["gitlab", "bitbucket", "gitea", "forgejo", "codeberg"].contains(&word))
        })
    }
}

/// What a coding-gateway operation does to a branch that others merge into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gateway {
    /// Merges one pull request, pinned by `sha`.
    Merge,
    /// Merges or queues a pull request without a head.
    Unpinned,
    /// Commits files to the branch it names, or deletes it.
    Write,
    /// Merges nothing. The gateway itself keeps its branch writes off the default branch.
    Harmless,
}

/// Every operation of the coding gateway. An operation that is not listed is refused where paths
/// are protected, so a new one is classified here before it can be used there.
const GATEWAY: &[(Gateway, &[&str])] = &[
    (Gateway::Merge, &["pulls_merge"]),
    (
        Gateway::Unpinned,
        &["pulls_auto_merge_enable", "pulls_merge_queue_enqueue"],
    ),
    (
        Gateway::Write,
        &["branches_delete", "commits_create_file_changes"],
    ),
    (
        Gateway::Harmless,
        &[
            "actions_artifact_download",
            "actions_artifact_extract",
            "actions_artifact_file_get",
            "actions_job_logs",
            "actions_runs_rerun_failed",
            "issues_comment_delete",
            "issues_comment_edit",
            "issues_comments_list",
            "issues_search",
            "issues_sub_issues_add",
            "issues_sub_issues_list",
            "issues_sub_issues_remove",
            "projects_item_field_set",
            "projects_items_list",
            "pulls_search",
            "actions_artifacts_list",
            "actions_runs_cancel",
            "actions_runs_get",
            "actions_runs_jobs_get",
            "actions_runs_list",
            "actions_runs_logs",
            "actions_runs_rerun",
            "branch_protection_get",
            "branches_claim",
            "branches_create",
            "branches_get",
            "branches_list",
            "checks_annotations_list",
            "code_search",
            "commits_checks",
            "commits_compare",
            "commits_files",
            "commits_get",
            "issues_assignees_add",
            "issues_assignees_remove",
            "issues_close",
            "issues_comment",
            "issues_create",
            "issues_get",
            "issues_labels_add",
            "issues_labels_remove",
            "issues_list",
            "issues_milestones_create",
            "issues_milestones_list",
            "issues_reopen",
            "issues_update",
            "pulls_assignees_add",
            "pulls_assignees_remove",
            "pulls_auto_merge_disable",
            "pulls_checks",
            "pulls_close",
            "pulls_comment",
            "pulls_commits_list",
            "pulls_convert_draft",
            "pulls_create",
            "pulls_files",
            "pulls_get",
            "pulls_labels_add",
            "pulls_labels_remove",
            "pulls_list",
            "pulls_list_files",
            "pulls_mark_ready",
            "pulls_merge_queue_dequeue",
            "pulls_merge_state",
            "pulls_reopen",
            "pulls_review",
            "pulls_review_comments_list",
            "pulls_review_thread_reply",
            "pulls_review_thread_resolve",
            "pulls_review_thread_unresolve",
            "pulls_review_threads_list",
            "pulls_reviewers_request",
            "pulls_reviews_list",
            "pulls_update",
            "pulls_update_branch",
            "releases_create",
            "releases_list",
            "repo_contents",
            "repo_tree",
            "repos_get",
            "repos_list",
            "rulesets_get",
            "rulesets_list",
            "tags_create",
            "tags_list",
            "workflows_disable",
            "workflows_dispatch",
            "workflows_enable",
            "workflows_list",
        ],
    ),
];

/// The GraphQL mutations that merge, queue, write commits to a branch or delete it. All but
/// `createCommitOnBranch` name only node ids, which do not say which repository they are in.
const MUTATIONS: &[&str] = &[
    "createcommitonbranch",
    "deleteref",
    "enablepullrequestautomerge",
    "enqueuepullrequest",
    "mergebranch",
    "mergepullrequest",
    "updateref",
    "updaterefs",
];

/// Argument names that carry a GraphQL document.
const DOCUMENTS: &[&str] = &[
    "document",
    "gql",
    "graphql",
    "mutation",
    "operation",
    "query",
];

/// Argument names that select what a general tool does.
const SELECTORS: &[&str] = &[
    "action",
    "command",
    "method",
    "op",
    "operation",
    "tool",
    "toolname",
];

/// Argument names that carry a command line, and the arguments of a command.
const COMMANDS: &[&str] = &[
    "argv",
    "cmd",
    "command",
    "commandline",
    "commands",
    "script",
];
const COMMAND_ARGUMENTS: &[&str] = &["args", "arguments"];

/// The shells whose input and `-c` argument are a command line.
const SHELLS: &[&str] = &["ash", "bash", "dash", "fish", "ksh", "sh", "zsh"];

/// The options of GitHub's command `gh` that take a value.
const GH_LONG: &[&str] = &[
    "author-email",
    "body",
    "body-file",
    "branch",
    "cache",
    "default-branch",
    "field",
    "header",
    "hostname",
    "input",
    "jq",
    "match-head-commit",
    "method",
    "preview",
    "raw-field",
    "repo",
    "source",
    "subject",
    "template",
];
const GH_SHORT: &str = "AbFfHpqRtX";

/// The options of `curl` and `wget` that take a value and could be read as something else.
const TRANSFER_LONG: &[&str] = &[
    "body-data",
    "body-file",
    "data",
    "data-ascii",
    "data-binary",
    "data-raw",
    "data-urlencode",
    "form",
    "form-string",
    "header",
    "json",
    "method",
    "post-data",
    "post-file",
    "request",
    "upload-file",
    "url",
    "user-agent",
];
const CURL_SHORT: &str = "AbCDdEeFHKmoPQrTtUuwXxYyz";
const WGET_SHORT: &str = "OPTUaeiot";

/// The parts of a repository's address that this module judges.
const ROUTES: &[&str] = &[
    "branches",
    "contents",
    "git",
    "merge-upstream",
    "merges",
    "pulls",
];

/// Argument names that carry the address of a request to be made.
const ADDRESSES: &[&str] = &["endpoint", "path", "route", "uri", "url"];

/// The methods that can stand before an address.
const METHODS: &[&str] = &["DELETE", "GET", "HEAD", "OPTIONS", "PATCH", "POST", "PUT"];

/// Argument names that carry the body of a request to be made.
const BODIES: &[&str] = &["body", "data", "json", "payload"];

/// Argument names that say the target is a pull request.
const PULL_ARGUMENTS: &[&str] = &[
    "mergerequestiid",
    "pr",
    "prid",
    "prnumber",
    "prurl",
    "pull",
    "pullid",
    "pullnumber",
    "pullrequest",
    "pullrequestid",
    "pullrequestnumber",
    "pullrequesturl",
    "pullurl",
];

/// Words for a pull request, and for the other things a merge tool names.
const PULLS: &[&str] = &[
    "mr",
    "mrs",
    "pr",
    "prs",
    "pull",
    "pullrequest",
    "pullrequests",
    "pulls",
];
const MERGED_INTO: &[&str] = &["auto", "branch", "branches", "queue"];

/// What tools do with a pull request that puts nothing on its base branch. `request` is not one of
/// them: every pull request has that word.
const PULL_OPERATIONS: &[&str] = &[
    "add", "approve", "assign", "close", "comment", "convert", "create", "dismiss", "draft",
    "edit", "label", "lock", "mark", "open", "ready", "remove", "reopen", "reply", "resolve",
    "review", "submit", "unassign", "unlock", "update",
];

/// Words that make a phrase with `merge` in it something else: a read, or the undoing of a merge.
const NOT_A_MERGE: &[&str] = &[
    "abort",
    "base",
    "can",
    "cancel",
    "check",
    "comment",
    "conflict",
    "conflicts",
    "delete",
    "dequeue",
    "describe",
    "diff",
    "disable",
    "fetch",
    "find",
    "get",
    "history",
    "is",
    "list",
    "message",
    "method",
    "methods",
    "preview",
    "read",
    "remove",
    "review",
    "search",
    "show",
    "state",
    "status",
    "undo",
    "view",
];

/// Verbs that change files or move a branch.
const WRITE_VERBS: &[&str] = &[
    "add",
    "amend",
    "append",
    "apply",
    "change",
    "commit",
    "create",
    "delete",
    "edit",
    "force",
    "insert",
    "modify",
    "move",
    "overwrite",
    "patch",
    "push",
    "put",
    "remove",
    "rename",
    "replace",
    "reset",
    "revert",
    "rewrite",
    "save",
    "set",
    "update",
    "upload",
    "upsert",
    "write",
];

/// What such a verb changes when it changes files, and when it moves a branch.
const FILE_OBJECTS: &[&str] = &[
    "change",
    "changes",
    "code",
    "commit",
    "commits",
    "content",
    "contents",
    "diff",
    "directory",
    "file",
    "files",
    "folder",
    "patch",
    "push",
];
const BRANCH_OBJECTS: &[&str] = &[
    "branch",
    "branches",
    "ref",
    "reference",
    "references",
    "refs",
];

/// Words after which a name says where, not what.
const PREPOSITIONS: &[&str] = &[
    "at", "by", "for", "from", "in", "into", "of", "on", "onto", "through", "to", "using", "via",
    "with",
];

/// The same names written as one word.
const WRITES_AS_ONE_WORD: &[&str] = &[
    "commitfiles",
    "createcommit",
    "createfile",
    "createorupdatefile",
    "createorupdatefilecontents",
    "createorupdatefiles",
    "deletefile",
    "pushcommits",
    "pushfiles",
    "updatefile",
];

/// Things on a git host that are neither files nor branches.
const OTHER_THINGS: &[&str] = &[
    "alert",
    "alerts",
    "artifact",
    "assignee",
    "assignees",
    "comment",
    "comments",
    "copilot",
    "discussion",
    "discussions",
    "gist",
    "gists",
    "issue",
    "issues",
    "label",
    "labels",
    "milestone",
    "notification",
    "notifications",
    "project",
    "projects",
    "release",
    "releases",
    "review",
    "reviewer",
    "reviewers",
    "reviews",
    "run",
    "runs",
    "star",
    "tag",
    "tags",
    "team",
    "user",
    "workflow",
    "workflows",
];

/// Words of a carrier whose texts are written for people: a mutation in them is a quotation.
const PROSE: &[&str] = &[
    "comment",
    "comments",
    "discussion",
    "discussions",
    "issue",
    "issues",
    "message",
    "messages",
    "note",
    "notes",
    "release",
    "releases",
    "reply",
    "review",
    "reviews",
];

/// Argument names of such a text, and of the text of a file.
const PROSE_TEXTS: &[&str] = &[
    "body",
    "comment",
    "commitmessage",
    "description",
    "message",
    "note",
    "summary",
    "text",
    "title",
];
const FILE_TEXTS: &[&str] = &[
    "content",
    "contents",
    "diff",
    "filetext",
    "newcontent",
    "newstr",
    "newstring",
    "newtext",
    "oldstr",
    "oldstring",
    "oldtext",
    "patch",
    "text",
];

/// Argument names that carry the files of a write; the names in such an object can be file names.
const FILE_SETS: &[&str] = &[
    "actions",
    "additions",
    "changes",
    "contents",
    "deletions",
    "filechanges",
    "files",
    "tree",
];

/// Argument names of the branch that is written, and of a branch that may only be its base.
const BRANCH_ARGUMENTS: &[&str] = &[
    "branch",
    "branchname",
    "destinationbranch",
    "headbranch",
    "newbranch",
    "ref",
    "refname",
    "refspec",
    "refspecs",
    "remotebranch",
    "remoteref",
    "targetbranch",
    "targetref",
];
const BASE_ARGUMENTS: &[&str] = &["base", "basebranch", "baseref"];

/// The class of a gateway operation, or `None` for one the table does not know.
fn gateway(op: &str) -> Option<Gateway> {
    GATEWAY
        .iter()
        .find(|(_, ops)| ops.contains(&op))
        .map(|(class, _)| *class)
}

/// What an HTTP request names: a branch or a file can stand in its address as well as in its body.
fn named_in_request(query: &[(String, String)], body: &Value) -> Value {
    let in_address = query.iter().map(|(name, value)| {
        let named = (name.clone(), Value::from(value.as_str()));
        Value::Object(std::iter::once(named).collect())
    });
    Value::Array(in_address.chain([body.clone()]).collect())
}

/// The merges in an HTTP request, read from its final URL and body.
pub(super) fn in_request(method: &str, url: &Url, body: Option<&Value>) -> Vec<Found> {
    if reads(method) || Host::is_other(url) {
        return Vec::new();
    }
    let query: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    let nothing = Value::Null;
    let body = body.unwrap_or(&nothing);
    if let Some(found) = route(method, url.path(), &query, body) {
        return vec![found];
    }
    let sent = named_in_request(&query, body);
    let words = segments(&decoded(url.path()));
    let on_gateway = matches!(words.as_slice(), [.., api, github]
        if api.eq_ignore_ascii_case("api") && github.eq_ignore_ascii_case("github"));
    let mut found = Vec::new();
    for (key, value) in &query {
        if DOCUMENTS.contains(&squashed(key).as_str()) {
            found.extend(mutation(value));
        }
    }
    let mut fields = query;
    collect_fields(body, &mut fields);
    let about_a_pull = words
        .iter()
        .any(|word| has_any(&tokens(word), PULLS) || word.eq_ignore_ascii_case("merge_requests"));
    let name = words.last().map(String::as_str).unwrap_or_default();
    if says_merge(name, about_a_pull || names_a_pull(&fields)) {
        found.push(unpinned(
            format!("{} {}", method.to_ascii_uppercase(), url.path()),
            repository(&fields),
        ));
    }
    if !about_a_pull {
        // `/git/push` is called what a tool calls `git_push`.
        let of_git = words.len() > 1 && words[words.len() - 2].eq_ignore_ascii_case("git");
        let name = match of_git {
            true => format!("git_{name}"),
            false => name.to_owned(),
        };
        found.extend(write(Host::Unknown, &name, &sent, &fields));
    }
    inside(body, "", on_gateway, &tokens(name), &mut found);
    let prose = says_write(name).is_some()
        || words
            .iter()
            .any(|word| has_any(&tokens(word), PROSE) || has_any(&tokens(word), PULLS));
    in_texts(body, "", prose, &tokens(name), &mut found);
    found
}

/// The merges and writes in a call of the MCP tool `tool` of `server`, its registered name and
/// address.
pub(super) fn in_tool(server: &str, tool: &str, arguments: &Value) -> Vec<Found> {
    let host = Host::of(server);
    if host == Host::Other {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut fields = Vec::new();
    collect_fields(arguments, &mut fields);
    if says_merge(tool, names_a_pull(&fields)) {
        found.push(unpinned(tool.to_owned(), repository(&fields)));
    }
    let on_gateway = squashed(tool).ends_with("githubcall");
    let words = tokens(tool);
    if sets_the_default_branch(&words, &fields) {
        found.push(unpinned(tool.to_owned(), repository(&fields)));
    }
    found.extend(write(host, tool, arguments, &fields));
    found.extend(arguments.as_object().and_then(delivery));
    inside(arguments, "", on_gateway, &words, &mut found);
    let prose = says_write(tool).is_some() || has_any(&words, PROSE) || has_any(&words, PULLS);
    in_texts(arguments, "", prose, &words, &mut found);
    if found.is_empty() && host == Host::GitHub && !on_gateway && in_doubt(tool) {
        let named = named_texts(arguments);
        found.push(Found {
            name: tool.to_owned(),
            repo: repository(&fields),
            kind: Kind::Unclear {
                branches: branches(&named).unwrap_or_default(),
                texts: named
                    .iter()
                    .flat_map(|(_, text)| spellings(text))
                    .chain(paths(tool, &named).unwrap_or_default())
                    .collect(),
            },
        });
    }
    found
}

fn unpinned(name: String, repo: Option<String>) -> Found {
    Found {
        name,
        repo,
        kind: Kind::Unpinned,
    }
}

fn reads(method: &str) -> bool {
    ["GET", "HEAD", "OPTIONS"]
        .iter()
        .any(|read| method.trim().eq_ignore_ascii_case(read))
}

// ── GitHub's routes ───────────────────────────────────────────────────────────────────────

/// The merge-like GitHub route `path` names, under any prefix and any percent-encoding.
fn route(method: &str, path: &str, query: &[(String, String)], body: &Value) -> Option<Found> {
    let mut text = path.to_owned();
    loop {
        let words = segments(&text);
        if let Some(found) =
            (0..words.len()).find_map(|start| route_at(method, &words[start..], query, body))
        {
            return Some(found);
        }
        let next = decoded_once(&text);
        if next == text {
            return None;
        }
        text = next;
    }
}

fn route_at(
    method: &str,
    words: &[String],
    query: &[(String, String)],
    body: &Value,
) -> Option<Found> {
    // GitHub's own words, in lower case and without a path parameter.
    let lower: Vec<String> = words
        .iter()
        .map(|word| {
            let word = word.split(';').next().unwrap_or_default();
            word.trim().to_ascii_lowercase()
        })
        .collect();
    let (repo, skip) = match lower.first()?.as_str() {
        // Another default branch is another branch that nobody checked.
        "repos" if words.len() == 3 && body.get("default_branch").is_some() => {
            return Some(Found {
                name: format!("{} /{}", method.to_ascii_uppercase(), words.join("/")),
                repo: Some(format!("{}/{}", words[1], words[2])),
                kind: Kind::Unpinned,
            });
        }
        "repos" if words.len() > 3 => (Some(format!("{}/{}", words[1], words[2])), 3),
        // A numeric id does not say which repository it is.
        "repositories"
            if words.len() == 2
                && words[1].bytes().all(|byte| byte.is_ascii_digit())
                && body.get("default_branch").is_some() =>
        {
            return Some(unpinned(
                format!("{} /{}", method.to_ascii_uppercase(), words.join("/")),
                None,
            ));
        }
        "repositories" if words.len() > 2 => (None, 2),
        _ => return None,
    };
    let rest: Vec<&str> = lower[skip..].iter().map(String::as_str).collect();
    let written = |branches, paths| Kind::Branch { branches, paths };
    // A branch or a file, as GitHub reads it: a caller's `a/b` can arrive as `a%2Fb`.
    let named_from = |at: usize| segments(&decoded(&words[at..].join("/"))).join("/");
    let kind = match rest.as_slice() {
        ["pulls", number, "merge"] => match &repo {
            Some(_) => Kind::Pull {
                number: number.parse().unwrap_or(0),
                pointer: String::new(),
            },
            None => Kind::Unpinned,
        },
        ["merges"] | ["merge-upstream"] => Kind::Unpinned,
        ["branches", .., "rename"] => {
            let branch = segments(&decoded(&words[skip + 1..words.len() - 1].join("/")));
            written(vec![branch.join("/")], None)
        }
        ["git", "refs"] => {
            let name = body.get("ref").and_then(Value::as_str).unwrap_or_default();
            written(
                vec![name.trim().strip_prefix("refs/heads/")?.to_owned()],
                None,
            )
        }
        ["git", "refs", "heads", _, ..] => written(vec![named_from(skip + 3)], None),
        ["contents", _, ..] => {
            let named = query
                .iter()
                .filter(|(key, _)| key == "branch")
                .map(|(_, value)| value.as_str())
                .chain(body.get("branch").and_then(Value::as_str))
                .map(str::trim)
                .filter(|branch| !branch.is_empty())
                .map(|branch| branch.strip_prefix("refs/heads/").unwrap_or(branch))
                .map(str::to_owned)
                .collect();
            written(named, Some(vec![named_from(skip + 1)]))
        }
        _ => return None,
    };
    Some(Found {
        name: format!(
            "{} /{}",
            method.trim().to_ascii_uppercase(),
            words.join("/")
        ),
        repo,
        kind,
    })
}

/// The segments of a path, with `\` read as `/` and dot segments resolved.
fn segments(path: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for segment in path.split(['/', '\\']) {
        match segment.trim() {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            segment => out.push(segment.to_owned()),
        }
    }
    out
}

/// `text` with one layer of percent-encoding removed.
fn decoded_once(text: &str) -> String {
    let bytes = text.as_bytes();
    let hex = |at: usize| {
        let digit = bytes.get(at).copied().map(char::from)?.to_digit(16)?;
        u8::try_from(digit).ok()
    };
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match (bytes[at], hex(at + 1), hex(at + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push(high * 16 + low);
                at += 3;
            }
            (byte, ..) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `text` with every layer of percent-encoding removed.
fn decoded(text: &str) -> String {
    let mut text = text.to_owned();
    loop {
        let next = decoded_once(&text);
        if next == text {
            return text;
        }
        text = next;
    }
}

// ── documents inside a request ────────────────────────────────────────────────────────────

/// The merges in a JSON document and in everything nested in it. `carrier` is what the tool or
/// address that carries the document calls itself.
fn inside(
    value: &Value,
    pointer: &str,
    on_gateway: bool,
    carrier: &[String],
    out: &mut Vec<Found>,
) {
    match value {
        Value::Object(object) => {
            let op = object.get("op").and_then(Value::as_str);
            let op = op.map(|op| op.trim().to_ascii_lowercase());
            let class = op.as_deref().and_then(gateway);
            if let Some(op) = &op {
                gateway_document(object, op, class, pointer, on_gateway, out);
            }
            // An address or a tool name does not prove which service answers, so the fields beside a
            // known operation are read like any other document's.
            general_document(object, class.is_some(), carrier, out);
            for (key, child) in object {
                let key = key.replace('~', "~0").replace('/', "~1");
                let on_gateway = on_gateway && class.is_none();
                inside(child, &format!("{pointer}/{key}"), on_gateway, carrier, out);
            }
        }
        Value::Array(items) => {
            for (at, child) in items.iter().enumerate() {
                inside(child, &format!("{pointer}/{at}"), on_gateway, carrier, out);
            }
        }
        _ => {}
    }
}

/// A request of the coding gateway: it names its operation in `op`.
fn gateway_document(
    object: &Map<String, Value>,
    op: &str,
    class: Option<Gateway>,
    pointer: &str,
    on_gateway: bool,
    out: &mut Vec<Found>,
) {
    let repo = object.get("repo").and_then(Value::as_str);
    let kind = match class {
        Some(Gateway::Merge) => Kind::Pull {
            number: number(object.get("pull_number")),
            pointer: pointer.to_owned(),
        },
        Some(Gateway::Unpinned) => Kind::Unpinned,
        Some(Gateway::Write) => {
            let named = named_texts(&Value::Object(object.clone()));
            Kind::Branch {
                branches: branches(&named).unwrap_or_default(),
                paths: paths(op, &named),
            }
        }
        Some(Gateway::Harmless) => return,
        None if on_gateway => Kind::Unpinned,
        None => return,
    };
    out.push(Found {
        name: op.to_owned(),
        repo: repo.map(str::to_owned),
        kind,
    });
}

/// A document that carries a GraphQL mutation, other HTTP requests, or the choice of a general
/// tool. `op_is_classed` is whether [`gateway_document`] already judged its `op`.
///
/// A name can occur in several spellings, and any of them may be the one the receiver reads, so
/// every one counts.
fn general_document(
    object: &Map<String, Value>,
    op_is_classed: bool,
    carrier: &[String],
    out: &mut Vec<Found>,
) {
    /// The text members whose name is `key` in any spelling, each with the name it has.
    fn texts<'a>(object: &'a Map<String, Value>, key: &str) -> Vec<(&'a str, &'a str)> {
        object
            .iter()
            .filter(|(name, _)| squashed(name) == key)
            .filter_map(|(name, value)| Some((name.as_str(), value.as_str()?)))
            .collect()
    }
    // The call of a tool carried as a document, as MCP itself writes one.
    if let (Some(tool), Some(arguments)) = (
        object.get("name").and_then(Value::as_str),
        object.get("arguments").filter(|value| value.is_object()),
    ) {
        let mut fields = Vec::new();
        collect_fields(arguments, &mut fields);
        if says_merge(tool, names_a_pull(&fields)) {
            out.push(unpinned(tool.to_owned(), repository(&fields)));
        }
        out.extend(write(Host::Unknown, tool, arguments, &fields));
        out.extend(arguments.as_object().and_then(delivery));
    }
    out.extend(deliveries(object));
    for (_, text) in DOCUMENTS.iter().flat_map(|key| texts(object, key)) {
        let commit = commit_on_branch(text, object.get("variables"));
        let Some(found) = commit.or_else(|| mutation(text)) else {
            continue;
        };
        // One that names no repository is judged most strictly, whatever else is in the document.
        let strictest = found.kind == Kind::Unpinned;
        if !out.contains(&found) {
            out.push(found);
        }
        if strictest {
            return;
        }
    }
    fn methods_of(object: &Map<String, Value>) -> Vec<Option<&str>> {
        ["method", "httpmethod"]
            .iter()
            .flat_map(|key| texts(object, key))
            .map(|(_, method)| Some(method))
            .collect()
    }
    let mut methods = methods_of(object);
    let mut bodies = bodies(object);
    // The options of a request can stand in a member of their own.
    if methods.is_empty() {
        for options in object.values().filter_map(Value::as_object) {
            let named = methods_of(options);
            if !named.is_empty() {
                methods.extend(named);
                bodies.extend(self::bodies(options));
            }
        }
        // An absent body beside one that is given says nothing.
        if bodies.iter().any(|body| !body.is_null()) {
            bodies.retain(|body| !body.is_null());
        }
    }
    if methods.is_empty() {
        let sends = |body: &Value| body.as_object().is_some_and(|body| !body.is_empty());
        methods.push(match carrier.last().map(String::as_str) {
            Some("get" | "head") => None,
            Some(method @ ("delete" | "patch" | "put")) => Some(method),
            _ => bodies.iter().any(sends).then_some("PUT"),
        });
    }
    for (_, text) in ADDRESSES.iter().flat_map(|key| texts(object, key)) {
        // `PATCH /repos/...` says its method itself.
        let (methods, text, a_route) = match text.trim().split_once(' ') {
            Some((method, rest)) if METHODS.contains(&method) => (vec![Some(method)], rest, true),
            _ => (methods.clone(), text, false),
        };
        let (text, sent, hidden) = with_parameters(object, text, a_route, &bodies);
        // Without a method it can be a description of the repository.
        let bodies = if methods == [None] { &bodies } else { &sent };
        for body in bodies {
            let found = methods
                .iter()
                .find_map(|method| address(*method, &text, body))
                .map(|mut found| {
                    if hidden {
                        found.repo = found.repo.as_deref().and_then(slug);
                        found = shown(found);
                    }
                    found
                });
            if let Some(found) = found.filter(|found| !out.contains(found)) {
                out.push(found);
            }
        }
    }
    for found in command_lines(object) {
        if !out.contains(&found) {
            out.push(found);
        }
    }
    let mut fields = Vec::new();
    for (name, choice) in SELECTORS.iter().flat_map(|key| texts(object, key)) {
        if op_is_classed && name == "op" {
            continue;
        }
        // A command line is no name, and neither is a GraphQL document.
        if (squashed(name) == "command" && choice.split_whitespace().nth(1).is_some())
            || mutation(choice).is_some()
        {
            continue;
        }
        if fields.is_empty() {
            collect_fields(&Value::Object(object.clone()), &mut fields);
        }
        if says_merge(choice, has_any(carrier, PULLS) || names_a_pull(&fields)) {
            let found = unpinned(choice.to_owned(), repository(&fields));
            // One that the gateway may not know is judged there as well.
            if !out.contains(&found) {
                out.push(found);
            }
            return;
        }
        let object = Value::Object(object.clone());
        out.extend(write(Host::Unknown, choice, &object, &fields));
    }
}

/// The writes of a delivery job: its source is committed to the branch of each output.
fn deliveries(input: &Map<String, Value>) -> Vec<Found> {
    // Only an inline source says which files it holds.
    let files = input
        .get("source")
        .and_then(|source| source.get("files"))
        .and_then(Value::as_array);
    let paths: Option<Vec<String>> = files.and_then(|files| {
        files
            .iter()
            .map(|file| Some(segments(file.get("path")?.as_str()?).join("/")))
            .collect()
    });
    let several = input.get("outputs").and_then(Value::as_array);
    input
        .get("output")
        .into_iter()
        .chain(several.into_iter().flatten())
        .filter_map(Value::as_object)
        .filter_map(|output| delivery_to(output, paths.clone()))
        .collect()
}

/// The write of a call that is a delivery itself. Its `branch_prefix` tells it from other calls,
/// and the service takes a branch only under that prefix.
fn delivery(call: &Map<String, Value>) -> Option<Found> {
    call.get("branch_prefix")?;
    delivery_to(call, None)
}

/// The write of one delivery, which commits `paths` to its `branch`; without a branch it makes a
/// new one.
fn delivery_to(output: &Map<String, Value>, paths: Option<Vec<String>>) -> Option<Found> {
    let text = |name: &str| output.get(name).and_then(Value::as_str).map(str::trim);
    text("repo")?;
    let branch = text("branch").filter(|branch| !branch.is_empty())?;
    // Another root changes where the files land, and pruning deletes files that are not listed.
    let whole = output.get("root").is_none_or(Value::is_null)
        && output
            .get("prune")
            .is_none_or(|prune| !prune.as_bool().unwrap_or(true));
    Some(Found {
        name: "delivery".to_owned(),
        repo: text("repo").and_then(slug),
        kind: Kind::Branch {
            branches: vec![
                branch
                    .strip_prefix("refs/heads/")
                    .unwrap_or(branch)
                    .to_owned(),
            ],
            paths: paths.filter(|_| whole),
        },
    })
}

/// The address `text` with its `{owner}` or `:owner` filled in from the members of `object`, what
/// the request sends, and whether a name is left that is not given.
///
/// What a route does not name itself stands beside it, or in a member of its own such as
/// `parameters`, and is sent as the body.
fn with_parameters(
    object: &Map<String, Value>,
    text: &str,
    mut a_route: bool,
    bodies: &[Value],
) -> (String, Vec<Value>, bool) {
    fn joined(given: &[&Map<String, Value>]) -> Value {
        let members = given.iter().flat_map(|members| members.iter());
        Value::Object(
            members
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        )
    }
    let nested = object.values().filter_map(Value::as_object);
    let mut given: Vec<&Map<String, Value>> = std::iter::once(object)
        .chain(nested)
        .chain(bodies.iter().filter_map(Value::as_object))
        .collect();
    let mut hidden = false;
    let parts: Vec<String> = text
        .split('/')
        .map(|part| {
            let braced = part
                .strip_prefix('{')
                .and_then(|part| part.strip_suffix('}'));
            let name = braced.map(|name| name.trim_start_matches('+'));
            let Some(name) = name.or_else(|| part.strip_prefix(':')) else {
                return part.to_owned();
            };
            a_route = true;
            let value = given.iter().find_map(|members| match members.get(name)? {
                Value::String(value) => Some(value.clone()),
                Value::Number(value) => Some(value.to_string()),
                _ => None,
            });
            hidden |= value.is_none();
            value.map_or_else(
                || part.to_owned(),
                |value| {
                    let value = value.replace('%', "%25");
                    value.replace('?', "%3F").replace('#', "%23")
                },
            )
        })
        .collect();
    let sent = if a_route {
        // Which of two members with one name is sent is not known, so either may be.
        let mut sent = vec![joined(&given)];
        given.reverse();
        let other = joined(&given);
        if !sent.contains(&other) {
            sent.push(other);
        }
        sent
    } else if bodies.iter().all(Value::is_null) {
        vec![Value::Object(object.clone())]
    } else {
        bodies.to_vec()
    };
    (parts.join("/"), sent, hidden)
}

/// Every body of the request that `object` describes, as a document; `null` for one that is absent
/// or cannot be read.
fn bodies(object: &Map<String, Value>) -> Vec<Value> {
    let mut out: Vec<Value> = BODIES
        .iter()
        .flat_map(|name| object.iter().filter(move |(key, _)| squashed(key) == *name))
        .map(|(_, body)| match body {
            Value::String(text) => json_document(text).unwrap_or_default(),
            body => body.clone(),
        })
        .collect();
    if out.is_empty() {
        out.push(Value::Null);
    }
    out
}

/// The merges in the texts of `value`: a JSON document, a form or a GraphQL document that a member
/// carries as text, under any name. `prose` is whether the carrier's texts are written for people
/// or are files.
fn in_texts(value: &Value, key: &str, prose: bool, carrier: &[String], out: &mut Vec<Found>) {
    match value {
        Value::Object(object) => {
            let has = |names: &[&str]| object.keys().any(|key| names.contains(&&*squashed(key)));
            // An object with an address or a method is a request to be sent, whatever carries it.
            let request = has(&["url", "uri", "endpoint", "method", "httpmethod"]);
            let known = object
                .get("op")
                .and_then(Value::as_str)
                .is_some_and(|op| gateway(&op.trim().to_ascii_lowercase()).is_some());
            let chosen = SELECTORS.iter().any(|selector| {
                object.iter().any(|(key, choice)| {
                    squashed(key) == *selector
                        && choice.as_str().is_some_and(|choice| {
                            let words = tokens(choice);
                            has_any(&words, PROSE)
                                || has_any(&words, PULLS)
                                || says_write(choice).is_some()
                        })
                })
            });
            let prose = !request && (prose || known || chosen);
            // GraphQL's own address is no file.
            let graphql = object.iter().any(|(key, path)| {
                squashed(key) == "path"
                    && path.as_str().is_some_and(|path| {
                        segments(&decoded(path))
                            .last()
                            .is_some_and(|last| last.eq_ignore_ascii_case("graphql"))
                    })
            });
            let file = !request && !graphql && has(&["path", "filepath", "filename", "file"]);
            // The texts of a set of files are files, whatever each is called.
            if prose && FILE_SETS.contains(&key) {
                let nested = object.values().filter(|child| !child.is_string());
                nested.for_each(|child| in_texts(child, "", prose, carrier, out));
                return;
            }
            for (key, child) in object {
                let name = squashed(key);
                // A commit that names its branch is judged by that.
                if DOCUMENTS.contains(&name.as_str())
                    && child.as_str().is_some_and(|text| {
                        commit_on_branch(text, object.get("variables")).is_some()
                    })
                {
                    continue;
                }
                let quoted = (prose && PROSE_TEXTS.contains(&name.as_str()))
                    || ((prose || file) && FILE_TEXTS.contains(&name.as_str()));
                if !(quoted && child.is_string()) {
                    in_texts(child, &name, prose, carrier, out);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                in_texts(item, key, prose, carrier, out);
            }
        }
        Value::String(text) => {
            let mut nested = Vec::new();
            if let Some(document) = json_document(text) {
                inside(&document, "", false, carrier, &mut nested);
                in_texts(&document, key, prose, carrier, &mut nested);
            } else if let Some(found) = mutation(text) {
                nested.push(found);
            } else if text.contains('=') {
                for (key, value) in url::form_urlencoded::parse(text.trim().as_bytes()) {
                    if DOCUMENTS.contains(&squashed(&key).as_str()) {
                        nested.extend(mutation(&value));
                    }
                }
            }
            for mut found in nested {
                // A merge inside a text has no object to write its pin into.
                if matches!(found.kind, Kind::Pull { .. }) {
                    found.kind = Kind::Unpinned;
                }
                if !out.contains(&found) {
                    out.push(found);
                }
            }
        }
        _ => {}
    }
}

/// The JSON object, list or text that `text` spells out.
fn json_document(text: &str) -> Option<Value> {
    let text = text.trim().trim_start_matches('\u{feff}');
    if !text.starts_with(['{', '[', '"']) {
        return None;
    }
    serde_json::from_str(text).ok()
}

/// Whether `text` is a GraphQL document, and not a sentence that has one in it.
fn is_graphql(text: &str) -> bool {
    let mut rest = text;
    loop {
        rest =
            rest.trim_start_matches(|ch: char| ch.is_whitespace() || ch == ',' || ch == '\u{feff}');
        match rest.strip_prefix('#') {
            Some(comment) => rest = comment.split_once('\n').map_or("", |(_, rest)| rest),
            None => break,
        }
    }
    let word: String = rest
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    rest.starts_with(['{', '"'])
        || ["mutation", "query", "subscription", "fragment"]
            .iter()
            .any(|start| word.eq_ignore_ascii_case(start))
}

/// The merge an HTTP request described inside a document makes. The pin of such a request cannot be
/// seen, and without a method only a route that merges and nothing else counts.
fn address(method: Option<&str>, text: &str, body: &Value) -> Option<Found> {
    if method.is_some_and(reads) {
        return None;
    }
    let base = Url::parse("https://address.invalid/").ok()?;
    let url = base.join(text.trim()).ok()?;
    let query: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    let mut found = route(method.unwrap_or("PUT"), url.path(), &query, body)?;
    match found.kind {
        Kind::Branch { .. } if method.is_none() => return None,
        Kind::Branch { .. } => {}
        Kind::Pull { .. } | Kind::Unpinned | Kind::Unclear { .. } => found.kind = Kind::Unpinned,
    }
    Some(found)
}

/// The merging mutation a GraphQL document names.
fn mutation(document: &str) -> Option<Found> {
    if !document.contains('{') || !is_graphql(document) {
        return None;
    }
    let words: Vec<&str> = document
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .collect();
    if !words
        .iter()
        .any(|word| word.eq_ignore_ascii_case("mutation"))
    {
        return None;
    }
    let name = words
        .iter()
        .find(|word| MUTATIONS.contains(&word.to_ascii_lowercase().as_str()))?;
    Some(unpinned(format!("GraphQL {name}"), None))
}

/// The commit that a GraphQL document makes, when it is the one thing the document changes on a
/// branch, and its repository and branch can be read.
fn commit_on_branch(document: &str, variables: Option<&Value>) -> Option<Found> {
    const COMMIT: &str = "createCommitOnBranch";
    if !document.contains(COMMIT) || mutation(document).is_none() {
        return None;
    }
    let others = document
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .map(str::to_ascii_lowercase)
        .any(|word| word != "createcommitonbranch" && MUTATIONS.contains(&word.as_str()));
    if others {
        return None;
    }
    let variables = match variables {
        Some(Value::String(text)) => json_document(text)?,
        Some(variables) => variables.clone(),
        None => Value::Null,
    };
    let mut inputs = Vec::new();
    for (at, _) in document.match_indices(COMMIT) {
        let arguments = document[at + COMMIT.len()..].trim_start();
        let arguments = arguments.strip_prefix('(')?.trim_start();
        // The operation can have the same name; its variables follow it.
        if arguments.starts_with('$') {
            continue;
        }
        let mut text = arguments
            .strip_prefix("input")?
            .trim_start()
            .strip_prefix(':')?;
        inputs.push(literal(&mut text, &variables, 0)?);
        text.trim_start().strip_prefix(')')?;
    }
    let [input] = inputs.as_slice() else {
        return None;
    };
    let branch = input.get("branch")?;
    if branch.get("id").is_some() {
        return None;
    }
    let name = branch.get("branchName")?.as_str()?;
    let files = |set: &str| input["fileChanges"][set].as_array().into_iter().flatten();
    let paths: Option<Vec<String>> = files("additions")
        .chain(files("deletions"))
        .map(|file| file["path"].as_str().map(spellings))
        .collect::<Option<Vec<_>>>()
        .map(|paths| paths.concat());
    Some(Found {
        name: format!("GraphQL {COMMIT}"),
        repo: Some(slug(branch.get("repositoryNameWithOwner")?.as_str()?)?),
        kind: Kind::Branch {
            branches: branches(&[("branch".to_owned(), name.to_owned())])?,
            paths: paths.filter(|paths| !paths.is_empty()),
        },
    })
}

/// Read one GraphQL value from the start of `text`. `None` when it is not plain enough to be sure
/// of; a number, a truth value or a name of an enum gives a null.
fn literal(text: &mut &str, variables: &Value, level: u8) -> Option<Value> {
    fn skip(text: &str) -> &str {
        text.trim_start_matches(|ch: char| ch.is_whitespace() || ch == ',')
    }
    fn word<'a>(text: &mut &'a str) -> Option<&'a str> {
        let end = text
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || "_-+.".contains(ch)))
            .unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        *text = rest;
        (!word.is_empty()).then_some(word)
    }
    if level > DEEPEST {
        return None;
    }
    *text = skip(text);
    if let Some(rest) = text.strip_prefix('$') {
        *text = rest;
        return variables.get(word(text)?).cloned();
    }
    if let Some(rest) = text.strip_prefix('{') {
        let mut object = Map::new();
        *text = skip(rest);
        while !text.starts_with('}') {
            let name = word(text)?;
            *text = text.trim_start().strip_prefix(':')?;
            let value = literal(text, variables, level + 1)?;
            if object.insert(name.to_owned(), value).is_some() {
                return None;
            }
            *text = skip(text);
        }
        *text = &text[1..];
        return Some(Value::Object(object));
    }
    if let Some(rest) = text.strip_prefix('[') {
        let mut list = Vec::new();
        *text = skip(rest);
        while !text.starts_with(']') {
            list.push(literal(text, variables, level + 1)?);
            *text = skip(text);
        }
        *text = &text[1..];
        return Some(Value::Array(list));
    }
    if text.starts_with('"') {
        if text.starts_with("\"\"\"") {
            return None;
        }
        let mut strings = serde_json::Deserializer::from_str(text).into_iter::<String>();
        let string = strings.next()?.ok()?;
        let end = strings.byte_offset();
        *text = &text[end..];
        return Some(Value::String(string));
    }
    word(text).map(|_| Value::Null)
}

fn number(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::Number(number)) => number.as_u64().unwrap_or(0),
        Some(Value::String(text)) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

// ── command lines ─────────────────────────────────────────────────────────────────────────

/// What the command lines in `object` do through GitHub's own command.
fn command_lines(object: &Map<String, Value>) -> Vec<Found> {
    let listed = |names: &[&str]| -> Vec<Vec<Vec<String>>> {
        object
            .iter()
            .filter(|(key, _)| names.contains(&squashed(key).as_str()))
            .filter_map(|(key, value)| match value {
                Value::String(line) => Some(commands(line)),
                Value::Array(words) => {
                    let words: Vec<String> = words
                        .iter()
                        .map(|word| match word {
                            Value::String(word) => word.clone(),
                            Value::Number(number) => number.to_string(),
                            // Whatever it is, it is not a name that can be read here.
                            _ => "$".to_owned(),
                        })
                        .collect();
                    // A list holds the words of one command, or several command lines.
                    let lines = squashed(key) == "commands"
                        || words
                            .first()
                            .is_some_and(|word| word.contains(char::is_whitespace));
                    Some(if lines {
                        words.iter().flat_map(|line| commands(line)).collect()
                    } else {
                        vec![words]
                    })
                }
                _ => None,
            })
            .collect()
    };
    let arguments = listed(COMMAND_ARGUMENTS);
    let mut lines = listed(COMMANDS);
    // `command` can be the program alone, with its arguments beside it.
    if lines.is_empty() {
        lines.push(vec![Vec::new()]);
    }
    let mut all = Vec::new();
    for mut line in lines {
        if let Some(last) = line.last_mut() {
            last.extend(arguments.iter().flatten().flatten().cloned());
        }
        all.append(&mut line);
    }
    let mut out = Vec::new();
    let to_a_shell = all.iter().any(|words| gives_to_a_shell(words));
    let mut judged = HashSet::new();
    for words in &all {
        run(words, to_a_shell, &mut judged, &mut out);
    }
    out
}

/// The commands of a text that a shell reads, each as its words without their quotes.
fn commands(text: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    // A quote that never ends hides what follows it, so then each line is read alone too.
    if read(&mut text.chars(), None, 0, &mut out) && text.contains('\n') {
        for line in text.lines() {
            read(&mut line.chars(), None, 0, &mut out);
        }
    }
    out
}

/// Read commands up to `closing`, those that a word substitutes included. Whether a quote was left
/// open.
fn read(
    chars: &mut Chars<'_>,
    closing: Option<char>,
    level: u8,
    out: &mut Vec<Vec<String>>,
) -> bool {
    fn end(word: &mut Option<String>, line: &mut [Vec<String>], to_a_file: &mut bool) {
        if let (Some(word), Some(words)) = (word.take(), line.last_mut())
            && !std::mem::take(to_a_file)
        {
            words.push(word);
        }
    }
    let mut line = vec![Vec::new()];
    let mut word: Option<String> = None;
    // Whether the next word is where a redirection goes, which the command does not get.
    let mut to_a_file = false;
    let mut quote = None;
    let mut open = false;
    let mut groups = 0_u32;
    let mut documents: Vec<HereDocument> = Vec::new();
    while let Some(ch) = chars.next() {
        if ch == '`' && closing == Some('`') {
            break;
        }
        if quote == Some(ch) {
            quote = None;
            continue;
        }
        if quote == Some('\'') {
            word.get_or_insert_default().push(ch);
            continue;
        }
        if ch == '\\' {
            if let Some(next) = chars.next().filter(|next| *next != '\n') {
                let word = word.get_or_insert_default();
                // Between double quotes it stays, except before what it escapes there.
                if quote.is_some() && !matches!(next, '$' | '`' | '"' | '\\') {
                    word.push(ch);
                }
                word.push(next);
            }
            continue;
        }
        if let Some(closing) = substitutes(ch, chars).filter(|_| level < DEEPEST) {
            word.get_or_insert_default().push('$');
            open |= read(chars, Some(closing), level + 1, out);
            continue;
        }
        if quote.is_some() {
            word.get_or_insert_default().push(ch);
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                word.get_or_insert_default();
            }
            '#' if word.is_none() => {
                // A comment runs to the end of its line.
                while chars.as_str().starts_with(|next: char| next != '\n') {
                    chars.next();
                }
            }
            '<' if chars.as_str().starts_with('<') => {
                end(&mut word, &mut line, &mut to_a_file);
                chars.next();
                if chars.as_str().starts_with('<') {
                    chars.next();
                    word = Some("<<<".to_owned());
                    end(&mut word, &mut line, &mut to_a_file);
                } else {
                    documents.extend(HereDocument::start(chars));
                }
            }
            // `<(...)` is a file with what the command in it says.
            '<' | '>' if chars.as_str().starts_with('(') && level < DEEPEST => {
                chars.next();
                word.get_or_insert_default().push('$');
                open |= read(chars, Some(')'), level + 1, out);
            }
            '<' | '>' | '&' if ch != '&' || chars.as_str().starts_with('>') => {
                // A number before it is not a word, but says what is redirected.
                let number = |word: &String| word.bytes().all(|byte| byte.is_ascii_digit());
                if ch != '&' && word.as_ref().is_some_and(number) {
                    word = None;
                }
                end(&mut word, &mut line, &mut to_a_file);
                while chars.as_str().starts_with(['<', '>', '&', '|']) {
                    chars.next();
                }
                to_a_file = true;
            }
            ')' if closing == Some(')') && groups == 0 => break,
            '\n' | ';' | '&' | '|' | '(' | ')' => {
                end(&mut word, &mut line, &mut to_a_file);
                match ch {
                    '(' => groups += 1,
                    ')' => groups = groups.saturating_sub(1),
                    _ => {}
                }
                if ch == '\n' {
                    let to_a_shell = line.iter().flatten().any(|word| is_a_shell(word));
                    for document in documents.drain(..) {
                        let text = document.body(chars);
                        let mut body = text.chars();
                        if to_a_shell && level < DEEPEST {
                            read(&mut body, None, level + 1, out);
                            continue;
                        }
                        // Another command can give this text to a shell.
                        out.push(vec![text.to_owned()]);
                        if !document.quoted {
                            while let Some(ch) = body.next() {
                                if ch == '\\' {
                                    body.next();
                                } else if let Some(closing) =
                                    substitutes(ch, &mut body).filter(|_| level < DEEPEST)
                                {
                                    read(&mut body, Some(closing), level + 1, out);
                                }
                            }
                        }
                    }
                    out.append(&mut line);
                }
                to_a_file = false;
                line.push(Vec::new());
            }
            ch if ch.is_whitespace() => end(&mut word, &mut line, &mut to_a_file),
            ch => word.get_or_insert_default().push(ch),
        }
    }
    end(&mut word, &mut line, &mut to_a_file);
    out.append(&mut line);
    open || quote.is_some()
}

/// How many commands are read inside one another.
const DEEPEST: u8 = 50;

/// What ends the command that starts at `ch`, whose start is then read.
fn substitutes(ch: char, chars: &mut Chars<'_>) -> Option<char> {
    match ch {
        '`' => Some('`'),
        '$' if chars.as_str().starts_with('(') => {
            chars.next();
            Some(')')
        }
        _ => None,
    }
}

fn is_a_shell(word: &str) -> bool {
    word.rsplit('/')
        .next()
        .is_some_and(|name| SHELLS.contains(&name))
}

/// A text in a command line that stands below it, up to a line that is `end`.
struct HereDocument {
    end: String,
    /// Whether nothing in it is substituted.
    quoted: bool,
    /// Whether tabs before a line do not count.
    tabs: bool,
}

impl HereDocument {
    /// Read the name after `<<`; `None` when no such line follows.
    fn start(chars: &mut Chars<'_>) -> Option<HereDocument> {
        let text = chars.as_str();
        let name = text.strip_prefix('-').unwrap_or(text);
        let tabs = name.len() < text.len();
        let name = name.trim_start_matches([' ', '\t']);
        let length = name
            .find(|ch: char| ch.is_whitespace() || ";&|()<>".contains(ch))
            .unwrap_or(name.len());
        let (name, rest) = name.split_at(length);
        let end = name.replace(['\'', '"', '\\'], "");
        let document = HereDocument {
            quoted: end.len() < name.len(),
            end,
            tabs,
        };
        if document.end.is_empty() || !rest.lines().skip(1).any(|line| document.ends_at(line)) {
            return None;
        }
        *chars = rest.chars();
        Some(document)
    }

    fn ends_at(&self, line: &str) -> bool {
        let line = line.trim_end_matches(['\n', '\r']);
        let line = if self.tabs {
            line.trim_start_matches('\t')
        } else {
            line
        };
        line == self.end
    }

    /// Read its text and the line that ends it.
    fn body<'a>(&self, chars: &mut Chars<'a>) -> &'a str {
        let text = chars.as_str();
        let mut at = 0;
        for line in text.split_inclusive('\n') {
            let start = at;
            at += line.len();
            if self.ends_at(line) {
                *chars = text[at..].chars();
                return &text[..start];
            }
        }
        *chars = "".chars();
        text
    }
}

/// Whether a command runs a text that it is given: it names a shell or `eval`, or it is only the
/// arguments of a program that is not named, with a `-c` among them.
fn gives_to_a_shell(words: &[String]) -> bool {
    let short = |word: &String| word.starts_with('-') && !word.starts_with("--");
    words
        .iter()
        .any(|word| is_a_shell(word) || matches!(word.as_str(), "eval" | "$SHELL" | "${SHELL}"))
        || (words.first().is_some_and(|word| word.starts_with('-'))
            && !is_for_github(words)
            && words.iter().any(|word| short(word) && word.contains('c')))
}

/// Whether these are the arguments of `gh`, for a tool that runs nothing else. Options can stand
/// before its command.
fn is_for_github(words: &[String]) -> bool {
    let first = match words.first() {
        Some(word) if word.starts_with('-') => options(words, GH_LONG, GH_SHORT).0.first().copied(),
        word => word.map(String::as_str),
    };
    matches!(first, Some("api" | "pr" | "repo"))
}

/// What one command does through `gh`, itself or in a command line that it is given. Beside a shell
/// (`to_a_shell`) each text can be that command line: which one it is depends on options and
/// variables. `judged` holds the texts that were judged before.
fn run(words: &[String], to_a_shell: bool, judged: &mut HashSet<String>, out: &mut Vec<Found>) {
    let mut found = Vec::new();
    if is_for_github(words) {
        found.extend(github_command(words));
    }
    for (at, word) in words.iter().enumerate() {
        match word.rsplit('/').next() {
            Some("gh") => found.extend(github_command(&words[at + 1..])),
            // Each part of a `curl` between `--next` is a request of its own.
            Some("curl") => {
                for words in words[at + 1..].split(|word| word == "--next" || word == "-:") {
                    found.extend(transfer(words, true));
                }
            }
            Some("wget") => found.extend(transfer(&words[at + 1..], false)),
            _ => {}
        }
        if !to_a_shell {
            continue;
        }
        // `NAME=text` gives a variable its text.
        let value = word.split_once('=').map(|(_, value)| value);
        for text in [Some(word.as_str()), value].into_iter().flatten() {
            if text.contains(char::is_whitespace) && judged.insert(text.to_owned()) {
                for words in commands(text) {
                    run(&words, true, judged, &mut found);
                }
            }
        }
    }
    for found in found {
        if !out.contains(&found) {
            out.push(found);
        }
    }
}

/// What a command names, and its options that have a value. `long` and `short` are the options that
/// take one. The `-G` and `--get` of `curl` and the `--disable-auto` of `gh` are
/// listed too, without a value.
fn options<'a>(
    words: &'a [String],
    long: &[&str],
    short: &str,
) -> (Vec<&'a str>, Vec<(&'a str, &'a str)>) {
    let mut named = Vec::new();
    let mut options = Vec::new();
    let mut words = words.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if let Some(name) = word.strip_prefix("--") {
            if let Some(option) = name.split_once('=') {
                options.push(option);
            } else if long.contains(&name) {
                options.push((name, words.next().unwrap_or_default()));
            } else if matches!(name, "disable-auto" | "get") {
                options.push((name, ""));
            }
        } else if let Some(letters) = word.strip_prefix('-') {
            // `-sR a/b` and `-XPUT`: the first letter that takes a value takes the rest.
            let at = letters.find(|letter: char| short.contains(letter));
            if letters[..at.unwrap_or(letters.len())].contains('G') {
                options.push(("G", ""));
            }
            if let Some(at) = at {
                let (letter, value) = letters[at..].split_at(1);
                let value = match value {
                    "" => words.next().unwrap_or_default(),
                    value => value.strip_prefix('=').unwrap_or(value),
                };
                options.push((letter, value));
            }
        } else {
            named.push(word);
        }
    }
    (named, options)
}

/// Whether a part of a command line holds a variable, or a name that `gh` fills in.
fn unseen(part: &str) -> bool {
    part.contains(['$', '}'])
}

/// Whether a branch or file is one that a command line does not show: `gh` also fills in `:branch`,
/// and reads `@name` from a file, and `[1-3]` is a range of `curl`.
fn is_unseen_name(name: &str) -> bool {
    unseen(name) || name.contains([':', '[']) || name.starts_with('@')
}

/// `found` without the branches and files that the command line does not show.
fn shown(mut found: Found) -> Found {
    if let Kind::Branch { branches, paths } = &mut found.kind {
        if branches.iter().any(|branch| is_unseen_name(branch)) {
            branches.clear();
        }
        if paths
            .as_ref()
            .is_some_and(|paths| paths.iter().any(|path| is_unseen_name(path)))
        {
            *paths = None;
        }
    }
    found
}

/// Whether a command line does not show all that a GraphQL document asks.
fn is_unseen_document(text: &str) -> bool {
    !is_graphql(text)
        || text
            .split('{')
            .skip(1)
            .any(|part| part.trim_start().starts_with('$'))
}

/// An address in a command line, where one variable can hold a repository's whole name or all that
/// comes before the route: the names that are not seen become `$`.
fn with_names(text: &str) -> String {
    let parts: Vec<&str> = text.split('/').collect();
    if let [.., "repos", name] = parts.as_slice()
        && unseen(name)
    {
        return format!("{text}/$");
    }
    // Only the first of the known names is the route; the rest can be a file or a branch.
    let route = parts
        .iter()
        .position(|part| ROUTES.contains(&part.split(['?', '#']).next().unwrap_or_default()));
    match route {
        Some(at) if at > 0 && unseen(parts[at - 1]) && (at < 3 || parts[at - 3] != "repos") => {
            format!("repos/$/$/{}", parts[at..].join("/"))
        }
        _ => text.to_owned(),
    }
}

/// The merges and writes that a command line's request makes, one at each of `addresses`. `hidden`
/// is whether its body is not shown.
fn requested(method: &str, addresses: &[&str], body: &Value, hidden: bool) -> Vec<Found> {
    addresses
        .iter()
        .filter(|text| !Url::parse(text).is_ok_and(|url| Host::is_other(&url)))
        .filter_map(|text| {
            let text = with_names(text);
            let found =
                address(Some(method), &text, body).or_else(|| unseen_route(method, &text, hidden));
            let mut found = found?;
            // `{owner}/{repo}` and a variable do not say which repository it is.
            found.repo = found.repo.as_deref().and_then(slug);
            Some(shown(found))
        })
        .collect()
}

/// A write at an address whose route, or whose change of a repository, is not shown.
fn unseen_route(method: &str, text: &str, hidden: bool) -> Option<Found> {
    if reads(method) {
        return None;
    }
    let path = text.split(['?', '#']).next().unwrap_or_default();
    let parts = segments(path);
    let at = parts.iter().position(|part| part == "repos")?;
    let [owner, name, rest @ ..] = &parts[at + 1..] else {
        return None;
    };
    let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
    let may_merge = match rest.as_slice() {
        [] => hidden && method.eq_ignore_ascii_case("PATCH"),
        ["pulls", _, route] | ["git", route, ..] if unseen(route) => true,
        ["git", "refs", name, ..] => unseen(name),
        [route, ..] => unseen(route),
    };
    may_merge.then(|| {
        unpinned(
            format!("{} {text}", method.to_ascii_uppercase()),
            Some(format!("{owner}/{name}")),
        )
    })
}

fn is_graphql_address(text: &str) -> bool {
    let path = text.split(['?', '#']).next().unwrap_or_default();
    path.trim_end_matches('/').ends_with("graphql")
}

/// The merges and writes that `curl`, or else `wget`, makes with these arguments.
fn transfer(words: &[String], curl: bool) -> Vec<Found> {
    let short = if curl { CURL_SHORT } else { WGET_SHORT };
    let (mut addresses, options) = options(words, TRANSFER_LONG, short);
    let given = |names: &[&str]| -> Vec<&str> {
        let given = options.iter().filter(|(name, _)| names.contains(name));
        given.map(|(_, value)| *value).collect()
    };
    addresses.extend(given(&["url"]));
    let data = given(&[
        "F",
        "body-data",
        "body-file",
        "d",
        "data",
        "data-ascii",
        "data-binary",
        "data-raw",
        "data-urlencode",
        "form",
        "form-string",
        "json",
        "post-data",
        "post-file",
    ]);
    let by_get = curl && !given(&["G", "get"]).is_empty();
    // With `wget` that letter is a time limit.
    let uploads = curl && !given(&["T", "upload-file"]).is_empty();
    let method = match given(&["X", "method", "request"]).last().copied() {
        Some(method) => method,
        None if uploads => "PUT",
        None if !data.is_empty() && !by_get => "POST",
        None => "GET",
    };
    let text = data.join("&");
    let body = json_document(&text).unwrap_or_else(|| {
        let fields = url::form_urlencoded::parse(text.as_bytes());
        Value::Object(
            fields
                .map(|(name, value)| (name.into_owned(), Value::from(value.into_owned())))
                .collect(),
        )
    });
    let from_a_file = uploads
        || !given(&["body-file", "post-file"]).is_empty()
        || data.iter().any(|text| text.starts_with('@'));
    let hidden = from_a_file || data.iter().any(|text| text.starts_with('$'));
    let mut out = requested(method, &addresses, &body, hidden);
    if addresses.iter().any(|text| is_graphql_address(text)) {
        let mut asked = Vec::new();
        inside(&body, "", false, &[], &mut asked);
        let unseen = match body.get("query").and_then(Value::as_str) {
            Some(document) => is_unseen_document(document),
            None => from_a_file || unseen(&text),
        };
        if asked.is_empty() && unseen {
            asked.push(unpinned("curl graphql".to_owned(), None));
        }
        out.extend(asked.into_iter().map(shown));
    }
    out
}

/// The merges and writes that `gh` makes with these arguments.
fn github_command(words: &[String]) -> Vec<Found> {
    let (named, options) = options(words, GH_LONG, GH_SHORT);
    let given = |names: &[&str]| -> Vec<&str> {
        let given = options.iter().filter(|(name, _)| names.contains(name));
        given.map(|(_, value)| *value).collect()
    };
    let repository = |name: &str| {
        let host = name.split('/').count() == 3 && !name.contains("://");
        let named = name.split_once('/').filter(|_| host);
        slug(named.map_or(name, |(_, rest)| rest))
    };
    match named.as_slice() {
        ["repo", "edit", rest @ ..] if !given(&["default-branch"]).is_empty() => {
            let repo = match rest {
                [name] => repository(name),
                _ => None,
            };
            vec![unpinned("gh repo edit".to_owned(), repo)]
        }
        // Without a name it is the local copy that is brought up to date.
        ["repo", "sync", rest @ ..] if !rest.is_empty() => {
            let repo = match rest {
                [name] => repository(name),
                _ => None,
            };
            vec![unpinned("gh repo sync".to_owned(), repo)]
        }
        ["pr", "merge", ..] if given(&["disable-auto"]).contains(&"") => Vec::new(),
        ["pr", "merge", pull @ ..] => {
            // An address decides, then the last `--repo`. Else it is the folder's, which is not
            // seen here.
            let repo = match pull.iter().find(|pull| pull.contains("://")) {
                Some(address) => slug(address),
                None => given(&["R", "repo"])
                    .last()
                    .and_then(|name| repository(name)),
            };
            vec![unpinned("gh pr merge".to_owned(), repo)]
        }
        ["api", addresses @ ..] => {
            let fields = given(&["f", "raw-field", "F", "field"]);
            let from_a_file = !given(&["input"]).is_empty();
            let body: Map<String, Value> = fields
                .iter()
                .filter_map(|field| field.split_once('='))
                .map(|(name, value)| (name.to_owned(), Value::from(value)))
                .collect();
            let body = Value::Object(body);
            // Only a request to GraphQL asks what such a document says.
            let asks = addresses
                .iter()
                .any(|text| is_graphql_address(text) || unseen(text));
            let asked: Vec<Found> = fields
                .iter()
                .filter(|_| asks)
                .filter_map(|field| Some(field.split_once('=')?.1))
                .filter_map(|text| {
                    let commit = commit_on_branch(text, Some(&body)).map(shown);
                    commit.or_else(|| mutation(text))
                })
                .collect();
            if !asked.is_empty() {
                return asked;
            }
            let document = body.get("query").and_then(Value::as_str);
            let unseen = from_a_file || document.is_some_and(is_unseen_document);
            if unseen && addresses.iter().any(|text| is_graphql_address(text)) {
                return vec![unpinned("gh api graphql".to_owned(), None)];
            }
            let method = given(&["X", "method"]).last().copied();
            let sends = from_a_file || !fields.is_empty();
            let method = method.unwrap_or(if sends { "POST" } else { "GET" });
            requested(method, addresses, &body, from_a_file)
        }
        _ => Vec::new(),
    }
}

// ── tools that say what they do ───────────────────────────────────────────────────────────

/// `name` in lower case without separators.
fn squashed(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// The words of a name: `mergePullRequest`, `merge-pull-request` and `mergepullrequest` all give a
/// `merge` and what is merged.
fn tokens(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut words = vec![String::new()];
    for (at, ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            words.push(String::new());
            continue;
        }
        let before = at.checked_sub(1).map(|at| chars[at]);
        let starts = ch.is_ascii_uppercase()
            && (before.is_some_and(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
                || (before.is_some_and(|ch| ch.is_ascii_uppercase())
                    && chars.get(at + 1).is_some_and(char::is_ascii_lowercase)));
        if starts {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut() {
            word.push(ch.to_ascii_lowercase());
        }
    }
    words
        .into_iter()
        .filter(|word| !word.is_empty())
        .flat_map(|word| {
            for verb in ["merge", "enqueue"] {
                let object = |rest: &str| PULLS.contains(&rest) || MERGED_INTO.contains(&rest);
                if let Some(rest) = word.strip_prefix(verb).filter(|rest| object(rest)) {
                    return vec![verb.to_owned(), rest.to_owned()];
                }
                if let Some(rest) = word.strip_suffix(verb).filter(|rest| object(rest)) {
                    return vec![rest.to_owned(), verb.to_owned()];
                }
            }
            vec![word]
        })
        .collect()
}

fn has_any(words: &[String], of: &[&str]) -> bool {
    words.iter().any(|word| of.contains(&word.as_str()))
}

/// Whether `name` says it merges or queues a pull request. `on_a_pull` is whether the request
/// around it is about one.
fn says_merge(name: &str, on_a_pull: bool) -> bool {
    let words = tokens(name);
    // A later step is about the pull request that an earlier one names.
    let on_a_pull = on_a_pull
        || has_any(&words, PULLS)
        || words
            .windows(2)
            .any(|pair| pair[0] == "merge" && pair[1].starts_with("request"));
    words
        .split(|word| matches!(word.as_str(), "and" | "or" | "then"))
        .any(|phrase| phrase_merges(phrase, on_a_pull))
}

/// Whether a tool makes another branch the default one, which is then a branch nobody checked.
fn sets_the_default_branch(words: &[String], fields: &[(String, String)]) -> bool {
    let changes = has_any(
        words,
        &["change", "edit", "modify", "patch", "set", "update"],
    );
    let by_name = has_any(words, &["default"]) && has_any(words, BRANCH_OBJECTS);
    let of_a_repository = has_any(words, &["repo", "repository", "settings"])
        && !has_any(words, &["content", "contents", "file", "files"])
        && fields
            .iter()
            .any(|(key, _)| squashed(key) == "defaultbranch");
    changes && (by_name || of_a_repository)
}

fn phrase_merges(phrase: &[String], on_a_pull: bool) -> bool {
    // A "merge request" is a thing, not an act.
    let mut on_a_pull = on_a_pull;
    let mut words: Vec<&str> = Vec::new();
    for word in phrase {
        if matches!(word.as_str(), "request" | "requests") && words.last() == Some(&"merge") {
            words.pop();
            words.push("pull");
            on_a_pull = true;
        } else {
            words.push(word);
        }
    }
    let accepts = on_a_pull && words.first() == Some(&"accept");
    let Some(verb) = words
        .iter()
        .position(|word| matches!(*word, "merge" | "automerge" | "enqueue" | "land"))
        .or(accepts.then_some(0))
    else {
        return false;
    };
    let object = words[verb + 1..]
        .iter()
        .take_while(|word| !PREPOSITIONS.contains(word))
        .last();
    if words[..verb].iter().any(|word| NOT_A_MERGE.contains(word))
        || object.is_some_and(|word| NOT_A_MERGE.contains(word))
    {
        return false;
    }
    let pull = words.iter().any(|word| PULLS.contains(word));
    match words[verb] {
        // Much else is put in a queue.
        "enqueue" => pull || (on_a_pull && words.len() == 1),
        "land" => pull || on_a_pull,
        "merge" => pull || on_a_pull || words.iter().any(|word| MERGED_INTO.contains(word)),
        _ => true,
    }
}

/// What a name says it writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Writes {
    Files,
    Branch,
}

/// Whether `name` says it writes files or moves a branch.
fn says_write(name: &str) -> Option<Writes> {
    if WRITES_AS_ONE_WORD.contains(&squashed(name).as_str()) {
        return Some(Writes::Files);
    }
    tokens(name)
        .split(|word| matches!(word.as_str(), "and" | "or" | "then"))
        .find_map(phrase_writes)
}

fn phrase_writes(phrase: &[String]) -> Option<Writes> {
    // The branch of a pull request is where work is done, not where it is merged.
    if has_any(phrase, PULLS) {
        return None;
    }
    let verb = phrase
        .iter()
        .position(|word| WRITE_VERBS.contains(&word.as_str()))?;
    if has_any(&phrase[..verb], NOT_A_MERGE) {
        return None;
    }
    let object = phrase[verb + 1..]
        .iter()
        .take_while(|word| !PREPOSITIONS.contains(&word.as_str()))
        .last();
    // `file_write` names its object first, and `write_to_file` after a preposition.
    let before = verb.checked_sub(1).map(|at| &phrase[at]);
    let object = object
        .or(before.filter(|word| {
            FILE_OBJECTS.contains(&word.as_str()) || BRANCH_OBJECTS.contains(&word.as_str())
        }))
        .or(phrase.last().filter(|word| {
            matches!(
                phrase[verb].as_str(),
                "append" | "insert" | "replace" | "write"
            ) && FILE_OBJECTS.contains(&word.as_str())
        }));
    match object.map(String::as_str) {
        // An image or a package is pushed to a registry.
        None if before.is_some_and(|word| {
            matches!(word.as_str(), "container" | "docker" | "image" | "package")
        }) =>
        {
            None
        }
        None => {
            let alone = phrase.len() == 1
                && matches!(
                    phrase[verb].as_str(),
                    "append" | "edit" | "insert" | "overwrite" | "replace" | "rewrite" | "write"
                );
            (alone || matches!(phrase[verb].as_str(), "commit" | "push")).then_some(Writes::Files)
        }
        Some(object) if FILE_OBJECTS.contains(&object) => Some(Writes::Files),
        // A new branch takes nothing from the one it starts at.
        Some(object) if BRANCH_OBJECTS.contains(&object) => {
            (!matches!(phrase[verb].as_str(), "add" | "create")).then_some(Writes::Branch)
        }
        Some(_) => None,
    }
}

/// The write that `name` says it makes with these arguments, when they are about a git repository.
fn write(host: Host, name: &str, arguments: &Value, fields: &[(String, String)]) -> Option<Found> {
    let writes = says_write(name)?;
    let words = tokens(name);
    // A push sends commits. Unless it says that it pushes files, a path beside it is where the
    // work is kept.
    let pushes = words.iter().any(|word| word == "push") && !has_any(&words, &["file", "files"]);
    let named = named_texts(arguments);
    let has = |names: &[&str]| {
        fields
            .iter()
            .chain(&named)
            .any(|(key, _)| names.contains(&squashed(key).as_str()))
    };
    let names_repository = has(&[
        "repo",
        "repository",
        "reponame",
        "repositoryname",
        "repofullname",
        "repositoryfullname",
        "repourl",
        "repositoryurl",
        "namewithowner",
    ]);
    let about_a_repository = match host {
        Host::GitHub => true,
        Host::Other => false,
        Host::Unknown => {
            names_repository
                || has(BRANCH_ARGUMENTS)
                || (words.iter().any(|word| word == "git") && pushes)
        }
    };
    if !about_a_repository {
        return None;
    }
    let ends_as = |verb: &str| words.last().is_some_and(|word| word == verb);
    // A commit in a workspace stays there until it is pushed.
    if ends_as("commit") && !names_repository && has(&["workspaceid"]) {
        return None;
    }
    // A push names the local branch too, where it says which remote one it writes. Its base is
    // where a new branch starts, not what it writes.
    let mut targets = named.clone();
    if pushes {
        let remote = has(&["refspec", "refspecs", "remotebranch", "remoteref"]);
        targets.retain(|(key, _)| {
            let local = matches!(key.as_str(), "branch" | "branchname" | "ref" | "refname");
            !((remote && local) || BASE_ARGUMENTS.contains(&key.as_str()))
        });
    }
    Some(Found {
        name: name.to_owned(),
        repo: repository(fields),
        kind: Kind::Branch {
            branches: branches(&targets)?,
            paths: match writes {
                Writes::Files if !pushes => paths(name, &named),
                Writes::Files | Writes::Branch => None,
            },
        },
    })
}

/// Whether a tool of GitHub's own server may write files or move a branch: its name neither starts
/// or ends as a read, nor ends as something else a git host holds. Its arguments do not say so: a
/// server is free to ignore them.
fn in_doubt(tool: &str) -> bool {
    let words = tokens(tool);
    let reads = |word: Option<&String>| {
        const READS: &[&str] = &[
            "check", "compare", "count", "describe", "download", "fetch", "find", "get", "is",
            "list", "preview", "read", "search", "show", "status", "view",
        ];
        word.is_some_and(|word| READS.contains(&word.as_str()))
    };
    let files = has_any(&words, FILE_OBJECTS);
    // `issue_write` and `actions_run_trigger` name their object first.
    let object = words
        .iter()
        .take_while(|word| !PREPOSITIONS.contains(&word.as_str()))
        .filter(|word| !matches!(word.as_str(), "trigger" | "write"))
        .last();
    let another_thing = object.is_some_and(|word| OTHER_THINGS.contains(&word.as_str()));
    let steps = words.split(|word| matches!(word.as_str(), "and" | "or" | "then"));
    // `create_and_ship_pull_request` does something else as well.
    let a_pull = !files
        && has_any(&words, PULLS)
        && steps.clone().all(|step| {
            has_any(step, PULL_OPERATIONS) || reads(step.first()) || reads(step.last())
        });
    // `search_and_replace` starts as a read.
    let then_writes = steps.skip(1).filter_map(|step| step.first()).any(|word| {
        WRITE_VERBS.contains(&word.as_str())
            || matches!(word.as_str(), "deploy" | "land" | "publish" | "ship")
    });
    let only_reads = !then_writes && (reads(words.first()) || reads(words.last()));
    let a_new_branch = has_any(&words, &["create"]) && has_any(&words, BRANCH_OBJECTS);
    !(only_reads || another_thing || a_pull || a_new_branch)
}

/// Every text in `value`, at any depth, with the name it stands under. A set of files can be an
/// object whose names are the files, or a list whose rows have a `name`, and can itself be written
/// as text.
fn named_texts(value: &Value) -> Vec<(String, String)> {
    fn walk(value: &Value, key: &str, a_row: bool, out: &mut Vec<(String, String)>) {
        let a_set = FILE_SETS.contains(&key);
        match value {
            Value::Object(object) => {
                for (name, child) in object {
                    let mut key = squashed(name);
                    if a_set && !a_row {
                        out.push(("path".to_owned(), name.clone()));
                    } else if a_set && key == "name" {
                        key = "path".to_owned();
                    }
                    walk(child, &key, false, out);
                }
            }
            Value::Array(items) => items.iter().for_each(|item| walk(item, key, true, out)),
            Value::String(text) => match json_document(text).filter(|_| a_set) {
                Some(document) if !document.is_string() => walk(&document, key, a_row, out),
                _ => out.push((key.to_owned(), text.clone())),
            },
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(value, "", false, &mut out);
    out
}

/// The branches a write names, without `refs/heads/`; empty means that it may be the default branch.
/// `None` when what it names is a tag.
fn branches(named: &[(String, String)]) -> Option<Vec<String>> {
    let of = |names: &[&str]| -> Vec<&str> {
        named
            .iter()
            .filter(|(key, _)| names.contains(&key.as_str()))
            .map(|(_, text)| text.trim())
            .filter(|text| !text.is_empty())
            .collect()
    };
    let mut refs = of(BRANCH_ARGUMENTS);
    if refs.is_empty() {
        refs = of(BASE_ARGUMENTS);
    }
    // Of `+from:to` the destination is written.
    let refs: Vec<&str> = refs
        .into_iter()
        .map(|name| name.rsplit_once(':').map_or(name, |(_, to)| to))
        .map(|name| name.trim_start_matches('+').trim())
        .collect();
    let is_a_tag = |name: &&str| name.starts_with("refs/tags/") || name.starts_with("tags/");
    if !refs.is_empty() && refs.iter().all(is_a_tag) {
        return None;
    }
    let names: Vec<String> = refs
        .into_iter()
        .filter(|name| !is_a_tag(name))
        .map(|name| name.strip_prefix("refs/").unwrap_or(name))
        .map(|name| name.strip_prefix("heads/").unwrap_or(name).to_owned())
        .collect();
    // `HEAD`, a pattern or an option does not say which branch it is.
    let says_which = names.iter().all(|name| is_a_branch(name));
    Some(if says_which { names } else { Vec::new() })
}

/// Whether git takes `name` as the name of one branch.
fn is_a_branch(name: &str) -> bool {
    !(name.is_empty()
        || name == "@"
        || name.eq_ignore_ascii_case("head")
        || name.starts_with('-')
        || name.contains("..")
        || name.contains("@{")
        || name.contains(|ch: char| ch.is_whitespace() || "~^:?*[\\".contains(ch)))
}

/// The files that the write `name` names; `None` when it does not say, or gives the change as a
/// patch. What may be a folder ends in `/`.
fn paths(name: &str, named: &[(String, String)]) -> Option<Vec<String>> {
    if named
        .iter()
        .any(|(key, _)| matches!(key.as_str(), "patch" | "patches" | "diff" | "diffs"))
    {
        return None;
    }
    let is_a_file = |key: &str| {
        (key.contains("path") && !key.starts_with("repo"))
            || key.contains("filename")
            || matches!(
                key,
                "file" | "files" | "from" | "to" | "source" | "target" | "destination"
            )
    };
    let words = tokens(name);
    let of_folders = has_any(&words, &["directory", "folder"]);
    // What has a text, or is the one file that a tool is for, is no folder.
    let of_files = !of_folders
        && (has_any(&words, &["file"])
            || named
                .iter()
                .any(|(key, _)| FILE_TEXTS.contains(&key.as_str())));
    let place = |text: &str| -> Vec<String> {
        let ends_as_a_folder = text.trim().ends_with('/');
        spellings(text)
            .into_iter()
            .filter(|path| !(of_files && path.is_empty()))
            .map(|mut path| {
                let mut folder = of_folders || ends_as_a_folder;
                if !of_files {
                    // A pattern may be anything in the folder that it is in.
                    let parts: Vec<&str> = path.split('/').collect();
                    let is_a_pattern = |part: &&str| part.contains(['*', '?', '[', '{']);
                    if let Some(at) = parts.iter().position(is_a_pattern) {
                        path = parts[..at].join("/");
                        folder = true;
                    }
                    let last = path.rsplit('/').next().unwrap_or_default();
                    folder |= !last.trim_start_matches('.').contains('.');
                }
                if folder {
                    path.push('/');
                }
                path
            })
            .collect()
    };
    let paths: Vec<String> = named
        .iter()
        .filter(|(key, _)| is_a_file(key))
        .flat_map(|(_, text)| {
            // One text can list several files.
            let listed = text
                .split([',', '\n'])
                .filter(|_| text.contains([',', '\n']));
            std::iter::once(text.as_str())
                .chain(listed)
                .flat_map(place)
                .collect::<Vec<_>>()
        })
        .collect();
    (!paths.is_empty()).then_some(paths)
}

/// A file name as it is written and as an address would be read.
fn spellings(text: &str) -> Vec<String> {
    let text = text.trim();
    let mut out = vec![segments(text).join("/"), segments(&decoded(text)).join("/")];
    out.dedup();
    out
}

/// Every named scalar in `value`, at any depth, with its name.
fn collect_fields(value: &Value, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(object) => {
            for (key, child) in object {
                match child {
                    Value::String(text) => out.push((key.clone(), text.clone())),
                    Value::Number(number) => out.push((key.clone(), number.to_string())),
                    child => collect_fields(child, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_fields(item, out)),
        _ => {}
    }
}

fn names_a_pull(fields: &[(String, String)]) -> bool {
    fields
        .iter()
        .any(|(key, _)| PULL_ARGUMENTS.contains(&squashed(key).as_str()))
}

/// The one repository the arguments name; `None` when they name none, or more than one.
fn repository(fields: &[(String, String)]) -> Option<String> {
    let mut owners = Vec::new();
    let mut names = Vec::new();
    let mut slugs = Vec::new();
    for (key, value) in fields {
        let value = value.trim();
        match squashed(key).as_str() {
            "owner" | "org" | "organization" | "repoowner" | "repositoryowner" => {
                owners.push(value.to_owned());
            }
            "repo" | "repository" | "reponame" | "repositoryname" | "fullname" | "repofullname"
            | "repositoryfullname" | "namewithowner" | "slug" => {
                if value.contains('/') {
                    slugs.push(slug(value));
                } else {
                    names.push(value.to_owned());
                }
            }
            "url" | "htmlurl" | "repourl" | "repositoryurl" | "pr" | "prurl" | "pullurl"
            | "pullrequest" | "pullrequesturl"
                if value.contains('/') =>
            {
                slugs.push(slug(value));
            }
            _ => {}
        }
    }
    for name in names {
        for owner in &owners {
            slugs.push(slug(&format!("{owner}/{name}")));
        }
        if owners.is_empty() {
            slugs.push(None);
        }
    }
    let mut slugs = slugs.into_iter();
    let first = slugs.next()??;
    slugs
        .all(|other| other.is_some_and(|other| other.eq_ignore_ascii_case(&first)))
        .then_some(first)
}

/// The `owner/name` at the start of a repository name, or of a repository or pull request address.
fn slug(text: &str) -> Option<String> {
    let path = match text.split_once("://") {
        Some((_, rest)) => rest.split_once('/')?.1,
        None => text.strip_prefix("git@github.com:").unwrap_or(text),
    };
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let words: Vec<&str> = path.split('/').filter(|word| !word.is_empty()).collect();
    let words = match words.as_slice() {
        ["repos", rest @ ..] => rest,
        words => words,
    };
    let [owner, name, ..] = words else {
        return None;
    };
    conveyor_store::repository::github_repo_slug(&format!("{owner}/{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(method: &str, url: &str, body: Value) -> Vec<Found> {
        let url = Url::parse(url).expect("a URL");
        in_request(method, &url, Some(&body))
    }

    fn pull(number: u64, pointer: &str) -> Kind {
        Kind::Pull {
            number,
            pointer: pointer.to_owned(),
        }
    }

    /// @verify=PROTMERGE.14
    #[test]
    fn every_spelling_of_the_merge_route_is_the_merge_route() {
        for path in [
            "/repos/acme/site/pulls/7/merge",
            "/api/v3/repos/acme/site/pulls/7/merge?x=1",
            "/repos/acme/site/pulls/7/merge/",
            "/repos/acme/site/pulls//7/merge",
            "/repos/acme/site/issues/../pulls/7/merge",
            "/repos/acme/site/issues/%2e%2e/pulls/7/merge",
            "/repos/acme/site/issues/.%2E/pulls/7/merge",
            "/repos/acme/site/issues/%252e%252e/pulls/7/merge",
            "/repos\\acme\\site\\pulls\\7\\merge",
            "/repos/acme/site/pulls/7%2Fmerge",
            "/repos/acme/site/pulls/7/%6d%65rge",
            "/repos/acme/site/pu\tlls/7/mer\nge",
            "/repos/acme/site/PULLS/7/Merge",
            "/repos/acme/site/pulls/7/merge;v=1",
        ] {
            let found = request("PUT", &format!("https://api.test{path}"), json!({}));
            assert_eq!(found.len(), 1, "{path:?}: {found:?}");
            assert_eq!(found[0].repo.as_deref(), Some("acme/site"), "{path:?}");
            assert_eq!(found[0].kind, pull(7, ""), "{path:?}");
        }
    }

    /// @verify=PROTMERGE.15
    #[test]
    fn github_routes_that_reach_a_branch_are_recognised() {
        let base = "https://api.test";
        for (method, path, body, repo, kind) in [
            (
                "POST",
                "/repos/a/b/merges",
                json!({"base": "main", "head": "x"}),
                true,
                Kind::Unpinned,
            ),
            (
                "POST",
                "/repos/a/b/merge-upstream",
                json!({}),
                true,
                Kind::Unpinned,
            ),
            (
                "PUT",
                "/repositories/9/pulls/7/merge",
                json!({}),
                false,
                Kind::Unpinned,
            ),
            (
                "POST",
                "/repositories/9/merges",
                json!({}),
                false,
                Kind::Unpinned,
            ),
            (
                "PATCH",
                "/repos/a/b/git/refs/heads/release/1",
                json!({"sha": "x"}),
                true,
                Kind::Branch {
                    branches: vec!["release/1".to_owned()],
                    paths: None,
                },
            ),
            (
                "POST",
                "/repos/a/b/git/refs",
                json!({"ref": "refs/heads/main"}),
                true,
                Kind::Branch {
                    branches: vec!["main".to_owned()],
                    paths: None,
                },
            ),
            (
                "PUT",
                "/repos/a/b/contents/migrations/1.sql",
                json!({}),
                true,
                Kind::Branch {
                    branches: vec![],
                    paths: Some(vec!["migrations/1.sql".to_owned()]),
                },
            ),
            (
                "DELETE",
                "/repos/a/b/contents/a.md?branch=lane",
                Value::Null,
                true,
                Kind::Branch {
                    branches: vec!["lane".to_owned()],
                    paths: Some(vec!["a.md".to_owned()]),
                },
            ),
        ] {
            let found = request(method, &format!("{base}{path}"), body);
            assert_eq!(found.len(), 1, "{path}: {found:?}");
            assert_eq!(found[0].repo.as_deref(), repo.then_some("a/b"), "{path}");
            assert_eq!(found[0].kind, kind, "{path}");
        }
        for (method, path, body) in [
            ("GET", "/repos/a/b/pulls/7/merge", json!({})),
            ("GET", "/repos/a/b/contents/a.md", json!({})),
            ("PUT", "/repos/a/b/pulls/7/update-branch", json!({})),
            ("PATCH", "/repos/a/b/pulls/7", json!({"base": "main"})),
            (
                "POST",
                "/repos/a/b/pulls",
                json!({"title": "merge the queue"}),
            ),
            (
                "POST",
                "/repos/a/b/git/refs",
                json!({"ref": "refs/tags/v1"}),
            ),
            (
                "POST",
                "/repos/a/b/issues/7/comments",
                json!({"body": "mutation { mergePullRequest }"}),
            ),
            (
                "POST",
                "/api/git/merge",
                json!({"workspace_id": "w", "branch": "lane"}),
            ),
            ("POST", "/documents/merge", json!({"files": ["a", "b"]})),
        ] {
            assert_eq!(
                request(method, &format!("{base}{path}"), body),
                vec![],
                "{path}"
            );
        }
    }

    /// @verify=PROTMERGE.16
    #[test]
    fn graphql_mutations_that_merge_are_recognised() {
        for name in [
            "mergePullRequest",
            "enqueuePullRequest",
            "enablePullRequestAutoMerge",
            "mergeBranch",
            "createCommitOnBranch",
            "updateRef",
            "updateRefs",
        ] {
            let document =
                format!("mutation M($i: ID!) {{ x: {name}(input: {{id: $i}}) {{ id }} }}");
            let body = json!({"query": document, "variables": {"i": "PR_1"}});
            let found = request("POST", "https://api.test/graphql", body.clone());
            assert_eq!(found, vec![unpinned(format!("GraphQL {name}"), None)]);
            assert_eq!(in_tool("", "graphql", &body), found);
        }
        for document in [
            "query { repository { pullRequest { mergeStateStatus } } }",
            "mutation { addComment(input: {}) { id } }",
            "mutation { dequeuePullRequest(input: {}) { id } }",
            "how does the mutation mergePullRequest work",
        ] {
            let body = json!({"query": document});
            assert_eq!(
                request("POST", "https://api.test/graphql", body),
                vec![],
                "{document}"
            );
        }
    }

    /// @verify=PROTMERGE.16 — a document is read beside a gateway operation, whatever carries it.
    #[test]
    fn a_gateway_operation_does_not_hide_a_document() {
        const MUTATION: &str = "mutation { mergePullRequest(input: {}) { clientMutationId } }";
        let merge = unpinned("GraphQL mergePullRequest".to_owned(), None);
        let elsewhere = "https://api.test/graphql";
        let gateway = "https://coding.test/api/github";
        for body in [
            json!({"op": "pulls_get", "query": MUTATION}),
            json!({"op": " Pulls_Get ", "query": MUTATION}),
            json!({"op": ["pulls_get"], "query": MUTATION}),
            json!({"op": "code_search", "repo": "a/b", "graphql": MUTATION}),
            json!([{"op": "pulls_list"}, {"op": "pulls_get", "query": MUTATION}]),
            json!({"op": "pulls_get", "input": {"op": "pulls_get", "query": MUTATION}}),
            json!({"Query": "{ viewer { login } }", "query": MUTATION}),
            json!({"Query": 1, "query": MUTATION}),
        ] {
            let want = vec![merge.clone()];
            assert_eq!(request("POST", elsewhere, body.clone()), want, "{body}");
            assert_eq!(in_tool("", "run", &body), want, "{body}");
        }
        // The gateway's address and tool name change nothing.
        for body in [
            json!({"op": "pulls_get", "query": MUTATION}),
            json!({"op": "code_search", "repo": "a/b", "query": MUTATION}),
            json!({"op": "pulls_get", "input": {"op": "pulls_get", "query": MUTATION}}),
            json!({"input": {"op": "pulls_get", "query": MUTATION}}),
            json!([{"op": "pulls_get", "query": MUTATION}]),
        ] {
            let want = vec![merge.clone()];
            assert_eq!(request("POST", gateway, body.clone()), want, "{body}");
            assert_eq!(in_tool("", "github_call", &body), want, "{body}");
        }
        // A search text, a file path and a comment are none of them a document that merges.
        for body in [
            json!({"op": "code_search", "repo": "a/b", "query": "mutation mergePullRequest"}),
            json!({"op": "code_search", "repo": "a/b", "query": "fn merge() { path:src"}),
            json!({"op": "repo_contents", "repo": "a/b", "path": "docs/pulls/merge.md"}),
            json!({"op": "repo_contents", "repo": "a/b", "path": ".github/workflows/merge.yml"}),
            json!({"op": "issues_comment", "repo": "a/b", "issue_number": 7, "body": MUTATION}),
        ] {
            assert_eq!(request("POST", gateway, body.clone()), vec![], "{body}");
            assert_eq!(in_tool("", "github_call", &body), vec![], "{body}");
        }
    }

    /// @verify=PROTMERGE.15 — every address, method and choice in a document is read.
    #[test]
    fn a_gateway_operation_does_not_hide_a_request() {
        let site = Some("acme/site".to_owned());
        let route = "/repos/acme/site/pulls/7/merge";
        for body in [
            json!({"op": "pulls_get", "method": "PUT", "path": route}),
            json!({"op": "pulls_get", "url": format!("https://api.github.com{route}")}),
            json!({"Method": "GET", "method": "PUT", "path": route}),
            json!({"op": "pulls_get", "action": "merge_pull_request", "repo": "acme/site"}),
            json!({"op": "pulls_get", "Op": "pulls_merge", "repo": "acme/site", "pull_number": 7}),
        ] {
            let found = in_tool("", "run", &body);
            assert_eq!(found.len(), 1, "{body}: {found:?}");
            assert_eq!(found[0].repo, site, "{body}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{body}");
        }
        // One address does not stand in for another.
        let two = json!({"endpoint": "/repos/acme/other/pulls/1/merge", "url": route});
        let repos: Vec<_> = in_tool("", "run", &two)
            .into_iter()
            .map(|found| found.repo)
            .collect();
        assert_eq!(repos, vec![Some("acme/other".to_owned()), site]);

        // A gateway request that another service carries is judged by its operation alone, so its
        // merge can still be pinned.
        let jobs = "https://coding.test/api/jobs";
        let carried = |op: &str| json!({"input": {"op": op, "repo": "a/b", "pull_number": 7}});
        let found = request("POST", jobs, carried("pulls_merge"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].kind, pull(7, "/input"));
        for (_, ops) in GATEWAY
            .iter()
            .filter(|(class, _)| *class == Gateway::Harmless)
        {
            for op in *ops {
                let body = carried(op);
                assert_eq!(request("POST", jobs, body.clone()), vec![], "{op}");
                assert_eq!(in_tool("", "run", &body), vec![], "{op}");
                let gateway = "https://coding.test/api/github";
                assert_eq!(request("POST", gateway, body["input"].clone()), vec![]);
                assert_eq!(in_tool("", "github_call", &body["input"]), vec![], "{op}");
            }
        }
    }

    /// @verify=PROTMERGE.17
    #[test]
    fn every_gateway_operation_is_classified() {
        let mut declared = Vec::new();
        fn constants(schema: &Value, out: &mut Vec<String>) {
            match schema {
                Value::Object(object) => {
                    if let Some(name) = object.get("const").and_then(Value::as_str) {
                        out.push(name.to_owned());
                    }
                    if let Some(names) = object.get("enum").and_then(Value::as_array) {
                        out.extend(names.iter().filter_map(Value::as_str).map(str::to_owned));
                    }
                    object.values().for_each(|child| constants(child, out));
                }
                Value::Array(items) => items.iter().for_each(|child| constants(child, out)),
                _ => {}
            }
        }
        for action in crate::registry::registry().iter() {
            let crate::spec::HandlerRef::External { path, .. } = &action.handler else {
                continue;
            };
            if path.as_ref() != "/api/github" {
                continue;
            }
            let schema = action.input_schema();
            let mut op = schema["properties"]["op"].clone();
            if let Some(name) = op["$ref"].as_str().and_then(|name| name.strip_prefix('#')) {
                op = schema.pointer(name).expect("the op schema").clone();
            }
            let before = declared.len();
            constants(&op, &mut declared);
            assert!(
                declared.len() > before,
                "{} declares its op: {op}",
                action.name
            );
        }
        assert!(declared.len() > 40, "the gateway's actions: {declared:?}");
        for op in &declared {
            assert!(
                gateway(op).is_some(),
                "{op} has no class in the merge table; decide whether it merges"
            );
        }
        let mut listed: Vec<&str> = GATEWAY
            .iter()
            .flat_map(|(_, ops)| ops.iter().copied())
            .collect();
        assert_eq!(listed.len(), 94, "the gateway's operations");
        listed.sort_unstable();
        listed.dedup();
        assert_eq!(listed.len(), 94, "each is listed once");
    }

    #[test]
    fn gateway_documents_are_found_wherever_they_sit() {
        let job = json!({
            "kind": "github",
            "a/b": [{"op": "pulls_get"}, {"op": " Pulls_Merge ", "repo": "a/b", "pull_number": "7"}]
        });
        let found = request("POST", "https://coding.test/api/jobs", job.clone());
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].kind, pull(7, "/a~1b/1"));
        assert_eq!(
            job.pointer("/a~1b/1").expect("the merge")["repo"],
            json!("a/b")
        );

        let gateway = "https://coding.test/api/github";
        for op in [
            "pulls_merge_queue_enqueue",
            "pulls_auto_merge_enable",
            "pulls_land",
        ] {
            let body = json!({"op": op, "repo": "a/b", "pull_number": 7});
            let want = vec![unpinned(op.to_owned(), Some("a/b".to_owned()))];
            assert_eq!(request("POST", gateway, body.clone()), want);
            assert_eq!(in_tool("", "github_call", &body), want);
        }
        for body in [
            json!({"op": "pulls_get", "repo": "a/b", "pull_number": 7}),
            json!({"op": "pulls_merge_queue_dequeue", "repo": "a/b", "pull_number": 7}),
        ] {
            assert_eq!(request("POST", gateway, body.clone()), vec![], "{body}");
        }
        let body = json!({"op": "commits_create_file_changes", "repo": "a/b", "branch": "lane",
            "changes": [{"path": "a.md", "content": "x"}, {"path": "b/c.md", "delete": true}]});
        assert_eq!(
            request("POST", gateway, body),
            vec![Found {
                name: "commits_create_file_changes".to_owned(),
                repo: Some("a/b".to_owned()),
                kind: Kind::Branch {
                    branches: vec!["lane".to_owned()],
                    paths: Some(vec!["a.md".to_owned(), "b/c.md".to_owned()]),
                },
            }]
        );
        // `op` means something else to another service.
        assert_eq!(in_tool("", "calculator", &json!({"op": "add"})), vec![]);
    }

    /// @verify=PROTMERGE.18
    #[test]
    fn a_tool_that_says_it_merges_is_recognised() {
        let site = Some("acme/site".to_owned());
        let plain = json!({"owner": "acme", "repo": "site", "pull_number": 7});
        for tool in [
            "merge_pull_request",
            "mergePullRequest",
            "github.merge-pr",
            "mergePR",
            "mergepull",
            "squash_and_merge",
            "enqueue_pull_request",
            "enable_auto_merge",
            "add_to_merge_queue",
            "check_and_merge_pull_request",
            "merge_merge_request",
            "accept_merge_request",
            "merge",
        ] {
            assert_eq!(
                in_tool("", tool, &plain),
                vec![unpinned(tool.to_owned(), site.clone())],
                "{tool}"
            );
        }
        for (arguments, repo) in [
            (json!({"repo": "acme/site"}), site.clone()),
            (
                json!({"pr_url": "https://github.com/acme/site/pull/7"}),
                site.clone(),
            ),
            (json!({"repo": "site"}), None),
            (json!({"id": "PR_1"}), None),
            (
                json!({"repo": "acme/site", "repository": "acme/other"}),
                None,
            ),
        ] {
            let found = in_tool("", "merge_pull_request", &arguments);
            assert_eq!(found.len(), 1, "{arguments}");
            assert_eq!(found[0].repo, repo, "{arguments}");
        }
        // A general tool says it in an argument, or carries the request itself.
        for (tool, arguments) in [
            (
                "pull_request_write",
                json!({"method": "merge", "repo": "acme/site"}),
            ),
            (
                "github",
                json!({"action": "merge_pull_request", "repo": "acme/site"}),
            ),
            (
                "http",
                json!({"method": "PUT", "path": "/repos/acme/site/pulls/7/merge"}),
            ),
            (
                "http",
                json!({"url": "https://api.github.com/repos/acme/site/pulls/7/merge"}),
            ),
        ] {
            let found = in_tool("", tool, &arguments);
            assert_eq!(found.len(), 1, "{arguments}: {found:?}");
            assert_eq!(found[0].repo, site, "{arguments}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{arguments}");
        }
        for tool in [
            "get_pull_request",
            "pull_request_merge_status",
            "list_merge_queue",
            "get_merge_state",
            "is_pull_request_merged",
            "create_merge_request",
            "update_pull_request_branch",
            "disable_auto_merge",
            "remove_from_merge_queue",
            "create_pull_request",
            "search_issues",
        ] {
            assert_eq!(in_tool("", tool, &plain), vec![], "{tool}");
        }
        for (tool, arguments) in [
            ("merge_contacts", json!({"ids": [1, 2]})),
            ("merge_pdfs", json!({"files": ["a.pdf"]})),
            ("enqueue_job", json!({"kind": "render"})),
            ("enqueue_message", json!({"queue": "mail"})),
            (
                "http",
                json!({"method": "GET", "path": "/repos/acme/site/pulls/7/merge"}),
            ),
            (
                "http",
                json!({"url": "https://api.github.com/repos/acme/site/contents/a.md"}),
            ),
            ("read_file", json!({"path": "crates/actions/src/lib.rs"})),
        ] {
            assert_eq!(in_tool("", tool, &arguments), vec![], "{tool}");
        }
    }

    /// @verify=PROTMERGE.26 — the files and the branch of a write are read however they are written.
    #[test]
    fn a_tool_that_says_it_writes_is_recognised() {
        let wrote = |name: &str, branches: &[&str], paths: Option<&[&str]>| Found {
            name: name.to_owned(),
            repo: Some("acme/site".to_owned()),
            kind: Kind::Branch {
                branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
                paths: paths.map(|paths| paths.iter().map(|&path| path.to_owned()).collect()),
            },
        };
        for (files, paths) in [
            (
                json!([{"path": "a.md", "content": "x"}, {"name": "b.md"}]),
                &["a.md", "b.md"][..],
            ),
            (
                json!({"a.md": "x", "b.md": {"content": "y"}}),
                &["a.md", "b.md"],
            ),
            (json!("[{\"path\": \"a.md\"}]"), &["a.md"]),
            (
                json!(["a.md", "/b%2Fc.md"]),
                &["a.md", "b%2Fc.md", "b/c.md"],
            ),
        ] {
            let arguments =
                json!({"repo": "acme/site", "branch": "refs/heads/x/y", "files": files});
            let want = vec![wrote("push_files", &["x/y"], Some(paths))];
            assert_eq!(in_tool("", "push_files", &arguments), want, "{arguments}");
            let call = json!({"method": "tools/call", "params": {"name": "push_files", "arguments": arguments}});
            assert_eq!(
                request("POST", "https://tools.test/mcp", call.clone()),
                want,
                "{call}"
            );
        }
        let site = json!({"repo": "acme/site"});
        assert_eq!(
            in_tool("", "commit", &site),
            vec![wrote("commit", &[], None)]
        );
        assert_eq!(
            in_tool("", "force_push", &site),
            vec![wrote("force_push", &[], None)]
        );
        // The object can come first, or after a preposition.
        for tool in [
            "file_write",
            "file_update",
            "write_to_file",
            "replace_in_file",
            "append_to_file",
            "apply_diff",
        ] {
            let found = in_tool("", tool, &site);
            assert_eq!(found, vec![wrote(tool, &[], None)], "{tool}");
        }
        for tool in [
            "branch_create",
            "issue_write",
            "create_from_file",
            "get_file",
            "list_commits",
            "create_branch",
            "create_issue",
            "update_label",
            "upload_asset",
        ] {
            assert_eq!(in_tool("", tool, &site), vec![], "{tool}");
        }
    }

    /// @verify=PROTMERGE.27 — a word in the name or an argument does not vouch for an unknown tool.
    #[test]
    fn an_unknown_tool_is_in_doubt_unless_its_name_says_otherwise() {
        let server = "mine https://api.githubcopilot.com/mcp/";
        let arguments = json!({"owner": "acme", "repo": "site", "branch": "main",
            "path": "migrations/9.sql", "action": "get", "method": "update"});
        for tool in [
            "repository_file",
            "sync_fork",
            "bulk_sync",
            "delete_folder_tree",
            "land_it",
            "pull_request_file_apply",
        ] {
            let found = in_tool(server, tool, &arguments);
            assert_eq!(found.len(), 1, "{tool}: {found:?}");
            let Kind::Unclear { branches, texts } = &found[0].kind else {
                panic!("{tool}: {found:?}");
            };
            assert_eq!(*branches, vec!["main"], "{tool}");
            assert!(texts.contains(&"migrations/9.sql".to_owned()), "{texts:?}");
            assert_eq!(
                in_tool("mine https://tools.test/mcp", tool, &arguments),
                vec![]
            );
        }
        for tool in [
            "get_file_contents",
            "issue_read",
            "actions_get",
            "issue_write",
            "actions_run_trigger",
            "create_issue",
            "add_issue_comment",
            "create_branch",
            "create_pull_request",
            "list_commits",
        ] {
            assert_eq!(in_tool(server, tool, &arguments), vec![], "{tool}");
        }
    }

    /// @verify=PROTMERGE.26 — a push writes the remote branch, and its base is never the target.
    #[test]
    fn a_push_is_judged_by_the_branch_it_writes() {
        let push = |more: Value| {
            let mut input = json!({"workspace_id": "w", "repo": "acme/site"});
            let object = input.as_object_mut().expect("an object");
            object.extend(more.as_object().expect("an object").clone());
            input
        };
        for (input, branches) in [
            (push(json!({})), &[][..]),
            (push(json!({"base": "main"})), &[]),
            (
                push(json!({"base": "1111111111111111111111111111111111111111"})),
                &[],
            ),
            (push(json!({"branch": "lane"})), &["lane"]),
            (push(json!({"remote_branch": "lane"})), &["lane"]),
            (
                push(json!({"remote_branch": "lane", "base": "main"})),
                &["lane"],
            ),
            (
                push(json!({"branch": "lane", "remote_branch": "release/1"})),
                &["release/1"],
            ),
            (
                push(json!({"branch": "main", "remote_branch": "lane"})),
                &["lane"],
            ),
        ] {
            let kind = Kind::Branch {
                branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
                paths: None,
            };
            for found in [
                in_tool("", "coding_action_git_push", &input),
                request("POST", "https://coding.test/api/git/push", input.clone()),
            ] {
                assert_eq!(found.len(), 1, "{input}: {found:?}");
                assert_eq!(found[0].kind, kind, "{input}");
            }
        }
        // Only a push has a local branch: a tool that writes `branch` ignores the other name.
        let file = json!({"repo": "a/b", "branch": "main", "remote_branch": "lane", "path": "a"});
        let found = in_tool("", "update_file", &file);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            matches!(&found[0].kind, Kind::Branch { branches, .. }
                if branches.contains(&"main".to_owned())),
            "{found:?}"
        );
        // A commit in a workspace reaches no repository.
        let commit = json!({"workspace_id": "w", "branch": "main", "message": "m"});
        assert_eq!(in_tool("", "coding_action_git_commit", &commit), vec![]);
        let new = json!({"repo": "a/b", "new_branch": "lane", "base_branch": "main", "path": "a"});
        let found = in_tool("", "commit_files", &new);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            matches!(&found[0].kind, Kind::Branch { branches, .. } if *branches == ["lane"]),
            "{found:?}"
        );
        let image = json!({"repository": "registry.test/app", "tag": "1"});
        assert_eq!(in_tool("", "docker_push", &image), vec![]);
    }

    /// @verify=PROTMERGE.25 — a delivery job writes the branch that its output names.
    #[test]
    fn a_delivery_is_judged_by_the_branch_it_writes() {
        let inline =
            json!({"kind": "inline", "files": [{"path": "migrations/9.sql", "text": "x"}]});
        let upload = json!({"kind": "upload", "sha256": "x"});
        let output = json!({"repo": "acme/site", "title": "t", "branch_prefix": "release",
            "branch": "release/1"});
        let mut moved = output.clone();
        moved["root"] = json!("site");
        let wrote = |paths: Option<&str>| Found {
            name: "delivery".to_owned(),
            repo: Some("acme/site".to_owned()),
            kind: Kind::Branch {
                branches: vec!["release/1".to_owned()],
                paths: paths.map(|path| vec![path.to_owned()]),
            },
        };
        let known = wrote(Some("migrations/9.sql"));
        for (input, want) in [
            (json!({"source": inline, "output": output}), &known),
            (json!({"source": inline, "outputs": [output]}), &known),
            (json!({"source": upload, "output": output}), &wrote(None)),
            (json!({"source": inline, "output": moved}), &wrote(None)),
        ] {
            let job = json!({"kind": "github_op", "input": input});
            let want = vec![want.clone()];
            let found = request("POST", "https://coding.test/api/jobs", job.clone());
            assert_eq!(found, want, "{job}");
            assert_eq!(in_tool("", "coding_jobs_create", &job), want, "{job}");
        }
        assert_eq!(in_tool("", "deliver", &output), vec![wrote(None)]);
        // The service has a prefix of its own for a job that names none.
        let output = json!({"repo": "acme/site", "title": "t", "branch": "coding/deliver/x"});
        let job = json!({"kind": "github_op", "input": {"source": upload, "output": output}});
        let found = request("POST", "https://coding.test/api/jobs", job);
        assert_eq!(found.len(), 1, "{found:?}");
        // Without a branch the job makes a new one.
        let new = json!({"repo": "acme/site", "title": "t", "branch_prefix": "release"});
        let job = json!({"kind": "github_op", "input": {"source": inline, "output": new}});
        assert_eq!(request("POST", "https://coding.test/api/jobs", job), vec![]);
        assert_eq!(in_tool("", "deliver", &new), vec![]);
    }

    /// @verify=PROTMERGE.15 — a command line is not a name, unless it runs GitHub's own command.
    #[test]
    fn a_command_line_is_not_the_name_of_a_merge() {
        for command in [
            "grep -rn merge_queue src",
            "pytest tests/test_merge_queue.py",
            "cargo test -p x merge_queue",
            "git merge feature-branch",
            "gh pr list --search merge",
        ] {
            let input = json!({"command": command});
            assert_eq!(in_tool("", "execute_command", &input), vec![], "{command}");
        }
        for command in [
            "merge_pull_request",
            "gh pr merge 7 --squash",
            "cd site && gh pr merge 7",
            "gh api -X PUT repos/acme/site/pulls/7/merge",
        ] {
            let input = json!({"command": command});
            let found = in_tool("", "execute_command", &input);
            assert_eq!(found.len(), 1, "{command}: {found:?}");
        }
    }

    /// @verify=PROTMERGE.26 — a push says no files: a path beside it is where the work is kept.
    #[test]
    fn a_push_does_not_say_which_files_it_changes() {
        for (tool, input, branches) in [
            (
                "git_push",
                json!({"path": "/srv/site", "remote": "origin", "branch": "main"}),
                &["main"][..],
            ),
            (
                "git_push",
                json!({"path": ".", "branch": "main"}),
                &["main"],
            ),
            (
                "git_push",
                json!({"path": ".", "branch": "lane", "remoteBranch": "release/1"}),
                &["release/1"],
            ),
            (
                "commit_and_push",
                json!({"path": ".", "files": ["a.md"], "branch": "main"}),
                &["main"],
            ),
            (
                "push_changes",
                json!({"path": ".", "branch": "main"}),
                &["main"],
            ),
            // It is a repository's branch, whichever that is.
            ("git_push", json!({"path": "."}), &[]),
        ] {
            let found = in_tool("", tool, &input);
            let kind = Kind::Branch {
                branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
                paths: None,
            };
            assert_eq!(found.len(), 1, "{tool} {input}: {found:?}");
            assert_eq!(found[0].kind, kind, "{tool} {input}");
        }
        // A tool that pushes files says which.
        let files = json!({"repo": "a/b", "branch": "main", "files": [{"path": "a.md"}]});
        let found = in_tool("", "push_files", &files);
        assert!(
            matches!(
                &found[..],
                [Found {
                    kind: Kind::Branch { paths: Some(_), .. },
                    ..
                }]
            ),
            "{found:?}"
        );
    }

    /// @verify=PROTMERGE.15 — each command of a command line is judged on its own.
    #[test]
    fn each_command_of_a_command_line_is_judged() {
        let judged = |input: &Value| in_tool("", "execute_command", input);
        for command in [
            "gh pr review 7 --approve && gh pr merge 7 --squash",
            "gh pr view 7 && gh pr merge 7 --squash",
            "gh pr merge 7 --squash && gh pr list",
            "gh pr merge 7 --squash; git status",
            "gh pr merge 7 --auto --squash --subject 'Fix the status'",
            "gh pr checks 7 || true\ngh pr merge 7",
            "gh pr view 7 --json state | cat; (gh pr merge 7)",
            "gh pr merge 7 --body 'a; b && gh pr list'",
            "if true; then gh pr merge 7; fi",
            "GH_TOKEN=x /usr/bin/gh pr \\\n  merge 7",
            "bash -lc \"gh pr view 7 && gh pr merge 7\"",
            "echo \"$(gh pr merge 7)\"",
            "gh -R \"$REPO\" pr merge 7",
            "gh api -X PUT 'repos/{owner}/{repo}/pulls/7/merge' --jq .status",
            "gh api graphql -f query='mutation { mergePullRequest(input: {}) { clientMutationId } }'",
        ] {
            let found = judged(&json!({"command": command}));
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{command}");
            assert_eq!(found[0].repo, None, "{command}");
        }
        for (command, repo) in [
            ("gh pr merge 7 -R acme/site", "acme/site"),
            ("gh pr merge 7 --repo=github.com/acme/site", "acme/site"),
            (
                "gh -R a/b pr merge https://github.com/acme/site/pull/7",
                "acme/site",
            ),
            (
                "gh api --method=PUT repos/acme/site/pulls/7/merge",
                "acme/site",
            ),
            (
                "gh api repos/acme/site/merges -f base=main -f head=x",
                "acme/site",
            ),
        ] {
            let found = judged(&json!({"command": command}));
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].repo.as_deref(), Some(repo), "{command}");
        }
        for input in [
            json!({"command": ["gh", "pr", "merge", "7"]}),
            json!({"argv": ["bash", "-lc", "gh pr view 7 && gh pr merge 7"]}),
            json!({"command": "gh", "args": ["pr", "merge", "7"]}),
            json!({"command": "pr merge 7"}),
        ] {
            assert_eq!(judged(&input).len(), 1, "{input}");
        }
        let written = judged(&json!({
            "command": "gh api -XPUT repos/acme/site/contents/migrations/9.sql -f branch=main"
        }));
        let kind = Kind::Branch {
            branches: vec!["main".to_owned()],
            paths: Some(vec!["migrations/9.sql".to_owned()]),
        };
        assert_eq!(written.len(), 1, "{written:?}");
        assert_eq!(written[0].kind, kind);
        for command in [
            "gh pr view 7 --json mergeStateStatus",
            "gh pr create --title 'Merge the pull request' --body 'then gh pr merge 7'",
            "gh api repos/acme/site/pulls/7/merge",
            "gh api repos/acme/site/contents/migrations/9.sql",
            "gh run list && git log --merges",
            "git commit -m 'gh pr merge 7'",
            "gh",
        ] {
            assert_eq!(judged(&json!({"command": command})), vec![], "{command}");
        }
    }

    /// @verify=PROTMERGE.26 — the branch of a push can be a refspec, whose destination is written,
    /// or no branch name at all.
    #[test]
    fn a_push_is_judged_by_the_destination_of_its_refspec() {
        for (branch, branches) in [
            ("HEAD:main", &["main"][..]),
            ("+lane:refs/heads/main", &["main"]),
            ("+main", &["main"]),
            ("HEAD:lane", &["lane"]),
            (":main", &["main"]),
            ("HEAD", &[]),
            ("@", &[]),
            ("--all", &[]),
            ("lane main", &[]),
            ("refs/heads/*:refs/heads/*", &[]),
        ] {
            for input in [
                json!({"path": ".", "remote": "origin", "branch": branch}),
                json!({"path": ".", "remote": "origin", "branch": "x", "refspec": branch}),
            ] {
                let found = in_tool("", "git_push", &input);
                let kind = Kind::Branch {
                    branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
                    paths: None,
                };
                assert_eq!(found.len(), 1, "{input}: {found:?}");
                assert_eq!(found[0].kind, kind, "{input}");
            }
        }
        let tag = json!({"path": ".", "branch": "HEAD:refs/tags/v1"});
        assert_eq!(in_tool("", "git_push", &tag), vec![]);
    }

    /// @verify=PROTMERGE.15 — text that a command only carries is not run.
    #[test]
    fn a_quoted_command_is_not_run() {
        let judged = |input: &Value| in_tool("", "execute_command", input);
        for command in [
            json!("git commit -m 'docs: explain `gh pr merge 7`'"),
            json!("git commit -m \"docs: explain \\`gh pr merge 7\\`\""),
            json!("gh pr create --title Docs --body 'Queue it with `gh pr merge 7 --auto`.'"),
            json!("gh pr create --body 'Use $(gh pr merge 7)'"),
            json!(["git", "commit", "-m", "docs: explain `gh pr merge`"]),
            json!("cat > docs/merge.md <<'EOF'\nRun `gh pr merge 7`, or\ngh pr merge 7\nEOF\nls"),
            json!("cat > docs/merge.md <<EOF\ngh pr merge 7\nEOF"),
            json!("grep -rc 'gh pr merge' docs"),
            json!("gh repo sync"),
        ] {
            assert_eq!(judged(&json!({"command": command})), vec![], "{command}");
        }
        for input in [
            json!({"command": "git commit -m \"see `gh pr merge 7`\""}),
            json!({"command": "echo \"it's $(gh pr merge \"7\")\""}),
            json!({"command": "gh pr merge $(gh pr view --json number -q .number)"}),
            json!({"command": "cat <<'EOF' > a.md\nit's text\nEOF\ngh pr merge 7"}),
            json!({"command": "cat <<EOF > a.md\n$(gh pr merge 7)\nEOF"}),
            json!({"command": "bash <<'EOF'\ngh pr merge 7\nEOF"}),
            json!({"command": "echo $((1 <<2))\ngh pr merge 7"}),
            json!({"command": "sudo bash -o pipefail -c 'gh pr merge 7'"}),
            json!({"command": ["gh pr view 7", "gh pr merge 7"]}),
            json!({"commands": ["ls", "gh pr merge 7"]}),
            json!({"command": "gh repo edit acme/site --default-branch other"}),
            json!({"command": "gh repo sync acme/site --branch main"}),
        ] {
            let found = judged(&input);
            assert_eq!(found.len(), 1, "{input}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{input}");
        }
    }

    /// @verify=PROTMERGE.15 — a text beside a shell or `eval` can be what it runs, wherever it
    /// stands.
    #[test]
    fn a_text_beside_a_shell_is_judged_as_a_command() {
        let judged = |tool: &str, input: &Value| in_tool("", tool, input);
        for command in [
            json!("sh -ce 'gh pr merge 7'"),
            json!("bash -cx 'gh pr view 7 && gh pr merge 7'"),
            json!("bash -c -- 'gh pr merge 7'"),
            json!("true && eval 'gh pr merge 7'"),
            json!("if true; then eval \"gh pr merge 7\"; fi"),
            json!("command eval 'gh pr merge 7'"),
            json!("echo 'gh pr merge 7' | sh"),
            json!("CMD='gh pr merge 7'; bash -c \"$CMD\""),
            json!("$SHELL -c 'gh pr merge 7'"),
            json!("cat > land.sh <<'EOF'\ngh pr merge 7\nEOF\nbash land.sh"),
            json!(["sh", "-ce", "gh pr merge 7"]),
            json!(["env", "bash", "-cl", "gh pr merge 7"]),
        ] {
            let input = json!({"command": command});
            let found = judged("execute_command", &input);
            assert_eq!(found.len(), 1, "{input}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{input}");
        }
        for (tool, arguments) in [
            ("bash", json!(["-c", "gh pr merge 7"])),
            ("run", json!(["-lc", "gh pr view 7; gh pr merge 7"])),
        ] {
            let found = judged(tool, &json!({"args": arguments}));
            assert_eq!(found.len(), 1, "{tool} {arguments}: {found:?}");
        }
        for command in [
            "sh -ce 'gh pr view 7'",
            "bash scripts/check.sh && git commit -m 'docs: the merge queue'",
            "git commit -m 'gh pr merge 7' && ls scripts",
            "eval 'gh pr list --search merge'",
        ] {
            let input = json!({"command": command});
            assert_eq!(judged("execute_command", &input), vec![], "{command}");
        }
    }

    /// @verify=PROTMERGE.15 — the arguments of `gh` can start with an option.
    #[test]
    fn the_arguments_of_gh_can_start_with_an_option() {
        for (arguments, repo) in [
            (json!(["-R", "acme/site", "pr", "merge", "7"]), "acme/site"),
            (json!(["--repo=acme/site", "pr", "merge", "7"]), "acme/site"),
            (
                json!(["-X", "PUT", "api", "repos/acme/site/pulls/7/merge"]),
                "acme/site",
            ),
        ] {
            for input in [
                json!({"args": arguments}),
                json!({"command": "gh", "args": arguments}),
            ] {
                let found = in_tool("", "gh", &input);
                assert_eq!(found.len(), 1, "{input}: {found:?}");
                assert_eq!(found[0].repo.as_deref(), Some(repo), "{input}");
            }
        }
        for arguments in [
            json!(["-R", "acme/site", "pr", "view", "7"]),
            json!([
                "-R",
                "acme/site",
                "pr",
                "create",
                "--body",
                "then gh pr merge 7"
            ]),
            json!(["-R", "acme/site", "run", "list"]),
        ] {
            let input = json!({"args": arguments});
            assert_eq!(in_tool("", "gh", &input), vec![], "{input}");
        }
    }

    /// @verify=PROTMERGE.15 — an address in a command line is judged like the request it makes, for
    /// `gh`, `curl` and `wget`, and also where a variable holds a part of it.
    #[test]
    fn an_address_in_a_command_line_is_judged() {
        let judged = |input: &Value| in_tool("", "execute_command", input);
        for (command, repo) in [
            ("gh api -X PUT repos/$GITHUB_REPOSITORY/pulls/7/merge", None),
            (
                "gh api -X PUT \"repos/$(gh repo view -q .n)/pulls/7/merge\"",
                None,
            ),
            ("gh api -X PUT \"$BASE/pulls/$N/merge\"", None),
            ("gh api repos/$REPO/merges -f base=main -f head=x", None),
            ("gh api -X PUT repos/acme/$NAME/pulls/7/merge", None),
            ("gh api -X PATCH repos/$REPO -f default_branch=x", None),
            ("gh api graphql -F query=@merge.graphql", None),
            (
                "api -X PUT repos/acme/site/pulls/7/merge",
                Some("acme/site"),
            ),
            ("repo edit acme/site --default-branch x", Some("acme/site")),
            (
                "curl -X PUT https://api.github.com/repos/acme/site/pulls/7/merge",
                Some("acme/site"),
            ),
            (
                "curl -sSXPUT -H 'Accept: x' -d '{}' \"$GITHUB_API_URL/repos/acme/site/pulls/7/merge\"",
                Some("acme/site"),
            ),
            (
                "curl https://api.github.com/repos/acme/site/merges -d '{\"base\": \"main\"}'",
                Some("acme/site"),
            ),
            (
                "wget -qO- --method=PUT https://api.github.com/repos/acme/site/pulls/7/merge",
                Some("acme/site"),
            ),
            (
                "curl https://api.github.com/graphql -d '{\"query\": \"mutation { mergePullRequest(input: {}) { id } }\"}'",
                None,
            ),
            ("curl https://api.github.com/graphql -d @merge.json", None),
        ] {
            let found = judged(&json!({"command": command}));
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{command}");
            assert_eq!(found[0].repo.as_deref(), repo, "{command}");
        }
        let args = json!({"args": ["api", "-X", "PUT", "repos/acme/site/pulls/7/merge"]});
        assert_eq!(in_tool("", "gh", &args).len(), 1);
        for command in [
            "curl https://api.github.com/repos/acme/site/pulls/7/merge",
            "curl -X POST https://api.github.com/repos/acme/site/issues -d '{\"title\": \"t\"}'",
            "curl -X PUT https://gitlab.com/api/v4/repos/a/b/pulls/7/merge",
            "curl https://api.github.com/graphql -d '{\"query\": \"{ viewer { login } }\"}'",
            "curl -d 'text=pulls/7/merge' https://chat.test/send",
            "gh api repos/$REPO/pulls/7",
            "gh api -X POST repos/$REPO/pulls -f title=t",
        ] {
            assert_eq!(judged(&json!({"command": command})), vec![], "{command}");
        }
    }

    /// @verify=PROTMERGE.26 — a GraphQL commit that names its repository and branch is judged by
    /// them.
    #[test]
    fn a_graphql_commit_is_judged_by_its_branch() {
        const COMMIT: &str = "mutation CreateCommitOnBranch($input: CreateCommitOnBranchInput!) {
            createCommitOnBranch(input: $input) { commit { oid } } }";
        let input = json!({
            "branch": {"repositoryNameWithOwner": "acme/site", "branchName": "issue/7-lane"},
            "message": {"headline": "#7 add: a guide"},
            "fileChanges": {"additions": [{"path": "guides/a.md", "contents": "eA=="}],
                "deletions": [{"path": "b.md"}]},
        });
        let wrote = |paths: Option<&[&str]>| Found {
            name: "GraphQL createCommitOnBranch".to_owned(),
            repo: Some("acme/site".to_owned()),
            kind: Kind::Branch {
                branches: vec!["issue/7-lane".to_owned()],
                paths: paths.map(|paths| paths.iter().map(|&path| path.to_owned()).collect()),
            },
        };
        let inline = "mutation { createCommitOnBranch(input: {branch: {repositoryNameWithOwner: \
            \"acme/site\", branchName: $b}, message: {headline: \"x\"}, expectedHeadOid: \"1\"}) \
            { commit { oid } } }";
        for (body, want) in [
            (
                json!({"query": COMMIT, "variables": {"input": input}}),
                wrote(Some(&["guides/a.md", "b.md"])),
            ),
            (
                json!({"query": COMMIT, "variables": json!({"input": input}).to_string()}),
                wrote(Some(&["guides/a.md", "b.md"])),
            ),
            (
                json!({"query": inline, "variables": {"b": "issue/7-lane"}}),
                wrote(None),
            ),
        ] {
            let found = request("POST", "https://api.github.com/graphql", body.clone());
            assert_eq!(found, vec![want.clone()], "{body}");
            assert_eq!(in_tool("", "graphql", &body), vec![want], "{body}");
        }
        // What cannot be read is not taken for a lane.
        let twice = format!("{COMMIT} mutation B {{ createCommitOnBranch(input: {{}}) {{ x }} }}");
        let hidden = inline.replace("$b", "$c # branchName: $b\n");
        let lane = json!({"input": input, "b": "issue/7-lane"});
        for (query, variables) in [
            (COMMIT.to_owned(), json!({})),
            (COMMIT.to_owned(), json!({"other": input})),
            (
                COMMIT.to_owned(),
                json!({"input": {"branch": {"id": "REF_1"}}, "lane": input}),
            ),
            (twice, lane.clone()),
            (hidden, lane),
        ] {
            let body = json!({"query": query, "variables": variables});
            let found = request("POST", "https://api.github.com/graphql", body.clone());
            assert_eq!(found.len(), 1, "{body}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{body}");
        }
    }

    /// @verify=PROTMERGE.15 — a tool that makes another branch the default one is judged like the
    /// request that does.
    #[test]
    fn a_tool_that_sets_the_default_branch_is_recognised() {
        let site = json!({"repo": "acme/site", "default_branch": "x"});
        for (tool, input) in [
            ("update_repository", site.clone()),
            ("edit_repo_settings", site.clone()),
            (
                "set_default_branch",
                json!({"repo": "acme/site", "branch": "x"}),
            ),
        ] {
            let found = in_tool("", tool, &input);
            let want = unpinned(tool.to_owned(), Some("acme/site".to_owned()));
            assert!(found.contains(&want), "{tool}: {found:?}");
        }
        for (tool, input) in [
            ("update_repository", json!({"repo": "acme/site"})),
            ("get_repository", site.clone()),
            ("create_repository", site),
        ] {
            assert_eq!(in_tool("", tool, &input), vec![], "{tool}");
        }
    }

    /// @verify=PROTMERGE.15 — what a command line does not show is not taken for something harmless.
    #[test]
    fn what_a_command_line_does_not_show_is_judged_strictly() {
        let judged = |command: &str| in_tool("", "execute_command", &json!({"command": command}));
        let wrote = |branches: &[&str], paths: Option<&[&str]>| Kind::Branch {
            branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
            paths: paths.map(|paths| paths.iter().map(|&path| path.to_owned()).collect()),
        };
        for (command, kind) in [
            (
                "gh api -X PATCH repos/acme/site/git/refs/heads/$BRANCH -f sha=$SHA -F force=true",
                wrote(&[], None),
            ),
            (
                "gh api -X PATCH 'repos/{owner}/{repo}/git/refs/heads/{branch}' -f sha=1",
                wrote(&[], None),
            ),
            (
                "gh api -X PUT repos/acme/site/contents/migrations/9.sql -f branch=\"$BRANCH\"",
                wrote(&[], Some(&["migrations/9.sql"])),
            ),
            (
                "for f in migrations/*.sql; do gh api -X PUT repos/acme/site/contents/$f -f branch=main; done",
                wrote(&["main"], None),
            ),
            (
                "curl -X PUT https://api.github.com/repos/acme/site/contents/$F -d '{\"branch\": \"main\"}'",
                wrote(&["main"], None),
            ),
            (
                "gh api -X PATCH repos/acme/site/git/refs/$REF -f sha=1",
                Kind::Unpinned,
            ),
            (
                "gh api -X PUT repos/acme/site/pulls/7/$ACTION",
                Kind::Unpinned,
            ),
            (
                "gh api -X PATCH repos/acme/site --input settings.json",
                Kind::Unpinned,
            ),
            ("gh api graphql -f query=\"$Q\"", Kind::Unpinned),
            (
                "gh api graphql -f query=\"$(cat merge.graphql)\"",
                Kind::Unpinned,
            ),
            (
                "gh api graphql -f query=\"$(cat <<'EOF'\nmutation { mergePullRequest(input: {}) { id } }\nEOF\n)\"",
                Kind::Unpinned,
            ),
            (
                "gh api graphql -f query=\"mutation { $M }\"",
                Kind::Unpinned,
            ),
            (
                "curl https://api.github.com/graphql -d \"{\\\"query\\\": \\\"$Q\\\"}\"",
                Kind::Unpinned,
            ),
            (
                "curl https://api.github.com/graphql -d '{\"query\": '\"$Q\"'}'",
                Kind::Unpinned,
            ),
            (
                "curl -X PUT https://api.github.com/repos/a/b/pulls/7/merge --next -X GET https://a.test/",
                Kind::Unpinned,
            ),
        ] {
            let found = judged(command);
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].kind, kind, "{command}");
        }
        for command in [
            "gh api graphql -F owner=a -f query='query($owner: String!) { user(login: $owner) { id } }'",
            "gh api graphql -f query='{ viewer { login } }'",
            "gh api repos/acme/site/contents/$F",
            "gh api -X POST repos/acme/site/issues/$N/comments -f body=x",
            "gh api -X PATCH repos/acme/site/pulls/$N -f title=x",
            "curl https://api.github.com/graphql -d '{\"query\": \"query($a: ID!) { node(id: $a) { id } }\"}'",
            "wget -T 30 -qO- https://api.github.com/repos/acme/site/contents/migrations/9.sql",
        ] {
            assert_eq!(judged(command), vec![], "{command}");
        }
    }

    /// @verify=PROTMERGE.25 — a commit through `gh api graphql` is judged by its branch too.
    #[test]
    fn a_graphql_commit_in_a_command_line_is_judged_by_its_branch() {
        for (branch, more, branches) in [
            ("\"issue/7-lane\"", "", &["issue/7-lane"][..]),
            ("$b", " -f b=issue/7-lane", &["issue/7-lane"]),
            ("\"main\"", "", &["main"]),
        ] {
            let command = format!(
                "gh api graphql{more} -f query='mutation($b: String) {{ createCommitOnBranch(input: \
                 {{branch: {{repositoryNameWithOwner: \"acme/site\", branchName: {branch}}}, \
                 message: {{headline: \"x\"}}}}) {{ commit {{ oid }} }} }}'"
            );
            let found = in_tool("", "execute_command", &json!({"command": command}));
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].repo.as_deref(), Some("acme/site"), "{command}");
            let kind = Kind::Branch {
                branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
                paths: None,
            };
            assert_eq!(found[0].kind, kind, "{command}");
        }
    }

    /// @verify=PROTMERGE.15 — a name that `gh` fills in, or reads from a file, is not shown.
    #[test]
    fn a_branch_that_gh_fills_in_is_not_taken_literally() {
        for (command, paths) in [
            (
                "gh api -X PATCH repos/acme/site/git/refs/heads/:branch -f sha=1 -F force=true",
                None,
            ),
            (
                "gh api -X PUT repos/acme/site/contents/migrations/9.sql -F branch=:branch",
                Some("migrations/9.sql"),
            ),
            (
                "gh api -X PUT repos/acme/site/contents/migrations/9.sql -F branch=@branch.txt",
                Some("migrations/9.sql"),
            ),
        ] {
            let found = in_tool("", "execute_command", &json!({"command": command}));
            let kind = Kind::Branch {
                branches: vec![],
                paths: paths.map(|path| vec![path.to_owned()]),
            };
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].kind, kind, "{command}");
        }
    }

    /// @verify=PROTMERGE.15 — each address of one command is a request.
    #[test]
    fn every_address_of_one_command_is_judged() {
        let judged = |input: Value| in_tool("", "execute_command", &input);
        let api = "https://api.github.com/repos";
        let wrote = |branch: &str| Kind::Branch {
            branches: vec![branch.to_owned()],
            paths: None,
        };
        let kinds = |found: Vec<Found>| found.into_iter().map(|one| one.kind).collect::<Vec<_>>();
        let refs = "acme/site/git/refs/heads";
        assert_eq!(
            kinds(judged(json!({"command": format!(
                "curl -X DELETE {api}/{refs}/lane-1 {api}/{refs}/release/1"
            )}))),
            vec![wrote("lane-1"), wrote("release/1")]
        );
        for program in ["curl -X PUT", "wget --method=PUT"] {
            let found = judged(json!({"command": format!(
                "{program} {api}/acme/other/pulls/1/merge {api}/acme/site/pulls/7/merge"
            )}));
            let repos: Vec<_> = found.iter().map(|one| one.repo.as_deref()).collect();
            assert_eq!(
                repos,
                vec![Some("acme/other"), Some("acme/site")],
                "{program}"
            );
        }
        // A document that is not shown counts beside another request too.
        let found = judged(json!({"command": format!(
            "curl -d @q.json {api}/{refs}/lane-1 https://api.github.com/graphql"
        )}));
        assert!(
            found
                .iter()
                .any(|one| one.kind == Kind::Unpinned && one.repo.is_none()),
            "{found:?}"
        );
        // A range of `curl` is no name, a number is a word, and the last `query` is sent.
        let range = Kind::Branch {
            branches: vec![],
            paths: None,
        };
        assert_eq!(
            kinds(judged(json!({"command": format!(
                "curl -X DELETE {api}/{refs}/release-[1-3]"
            )}))),
            vec![range]
        );
        assert_eq!(
            kinds(judged(json!({"command": "gh", "args": ["pr", "merge", 7]}))),
            vec![Kind::Unpinned]
        );
        let two = "gh api graphql \
            -f query='mutation { enablePullRequestAutoMerge(input: {}) { id } }' \
            -f query='mutation { mergePullRequest(input: {}) { id } }'";
        assert_eq!(judged(json!({"command": two})).len(), 2);
        // `-G` sends the data in the address, also among other letters.
        let read = format!("curl -sG -d ref=main {api}/acme/site/contents/migrations/9.sql");
        assert_eq!(judged(json!({"command": read})), vec![]);
        let not_an_option = format!("curl -X PUT -d -G {api}/acme/site/pulls/7/merge");
        assert_eq!(judged(json!({"command": not_an_option})).len(), 1);
    }

    /// @verify=PROTMERGE.25 — a method that stands apart from its address counts.
    #[test]
    fn a_method_beside_or_before_an_address_is_read() {
        let branch = "/repos/acme/site/git/refs/heads/main";
        for input in [
            json!({"url": format!("https://api.github.com{branch}"),
                "options": {"method": "PATCH", "body": "{\"sha\": \"1\"}"}}),
            json!({"route": format!("PATCH {branch}"), "sha": "1"}),
        ] {
            let found = in_tool("", "fetch", &input);
            assert_eq!(found.len(), 1, "{input}: {found:?}");
            let kind = Kind::Branch {
                branches: vec!["main".to_owned()],
                paths: None,
            };
            assert_eq!(found[0].kind, kind, "{input}");
        }
        let file = "/repos/acme/site/contents/migrations/9.sql";
        let written = json!({"url": format!("https://api.github.com{file}"),
            "options": {"method": "PUT", "body": "{\"branch\": \"lane-1\"}"}});
        let found = in_tool("", "fetch", &written);
        let kind = Kind::Branch {
            branches: vec!["lane-1".to_owned()],
            paths: Some(vec!["migrations/9.sql".to_owned()]),
        };
        assert_eq!(
            found.iter().map(|one| &one.kind).collect::<Vec<_>>(),
            vec![&kind]
        );
        for input in [
            json!({"url": format!("https://api.github.com{branch}"), "options": {"method": "GET"}}),
            json!({"route": format!("GET {branch}")}),
            json!({"route": "GET /repos/acme/site/pulls/7/merge"}),
        ] {
            assert_eq!(in_tool("", "fetch", &input), vec![], "{input}");
        }
    }

    /// @verify=PROTMERGE.25 — a route's own names are filled in from the members beside it.
    #[test]
    fn a_route_is_read_with_its_parameters() {
        let file = |branch: &str| Kind::Branch {
            branches: vec![branch.to_owned()],
            paths: Some(vec!["migrations/9.sql".to_owned()]),
        };
        let moved = Kind::Branch {
            branches: vec!["main".to_owned()],
            paths: None,
        };
        let contents = "/repos/{owner}/{repo}/contents/{path}";
        for (input, kind) in [
            (
                json!({"route": format!("PUT {contents}"), "owner": "acme", "repo": "site",
                    "path": "migrations/9.sql", "branch": "main", "content": "eA=="}),
                file("main"),
            ),
            (
                json!({"method": "PUT", "url": contents, "owner": "acme", "repo": "site",
                    "path": "migrations/9.sql", "branch": "lane-1"}),
                file("lane-1"),
            ),
            (
                json!({"route": format!("PUT {contents}"), "parameters": {"owner": "acme",
                    "repo": "site", "path": "migrations/9.sql", "branch": "main"}}),
                file("main"),
            ),
            (
                json!({"route": "PATCH /repos/{owner}/{repo}/git/refs/{ref}", "owner": "acme",
                    "repo": "site", "ref": "heads/main", "sha": "1"}),
                moved.clone(),
            ),
            (
                json!({"route": "PATCH /repos/acme/site", "default_branch": "lane"}),
                Kind::Unpinned,
            ),
            // Lane work, with the route filled in.
            (
                json!({"route": "PUT /repos/acme/site/contents/migrations/9.sql",
                    "branch": "lane-1", "message": "m"}),
                file("lane-1"),
            ),
            // A name that is not given is not shown.
            (
                json!({"route": "PUT /repos/acme/site/contents/{path}", "branch": "main"}),
                moved.clone(),
            ),
        ] {
            for server in ["", "mine https://api.githubcopilot.com/mcp/"] {
                let found = in_tool(server, "octokit_request", &input);
                assert_eq!(found.len(), 1, "{input}: {found:?}");
                assert_eq!(found[0].kind, kind, "{input}");
                assert_eq!(found[0].repo.as_deref(), Some("acme/site"), "{input}");
            }
        }
        let read = json!({"route": format!("GET {contents}"), "owner": "acme", "repo": "site",
            "path": "migrations/9.sql", "ref": "main"});
        assert_eq!(in_tool("", "octokit_request", &read), vec![]);
    }

    /// @verify=PROTMERGE.25 — a request that sends a document writes, and so does a tool whose name
    /// ends in the method.
    #[test]
    fn a_request_without_a_method_is_judged_by_what_it_sends() {
        let url = "https://api.github.com/repos/acme/site/contents/migrations/9.sql";
        let body = json!({"message": "m", "content": "eA==", "branch": "main"});
        for tool in ["http_put", "requests_put", "http_request"] {
            let found = in_tool("", tool, &json!({"url": url, "body": body}));
            assert_eq!(found.len(), 1, "{tool}: {found:?}");
            let kind = Kind::Branch {
                branches: vec!["main".to_owned()],
                paths: Some(vec!["migrations/9.sql".to_owned()]),
            };
            assert_eq!(found[0].kind, kind, "{tool}");
        }
        let branch = "https://api.github.com/repos/acme/site/git/refs/heads/release/1";
        assert_eq!(in_tool("", "http_delete", &json!({"url": branch})).len(), 1);
        for (tool, input) in [
            ("http_get", json!({"url": url})),
            ("fetch", json!({"url": url})),
            ("http_get", json!({"url": url, "body": {}})),
            ("delete_bookmark", json!({"url": branch})),
            ("save_note", json!({"url": url, "body": "See this file."})),
        ] {
            assert_eq!(in_tool("", tool, &input), vec![], "{tool} {input}");
        }
    }

    /// @verify=PROTMERGE.15 — only a request to GraphQL asks what a GraphQL document says.
    #[test]
    fn a_field_of_another_request_is_not_a_mutation() {
        let judged = |command: &str| in_tool("", "execute_command", &json!({"command": command}));
        let mutation = "mutation { mergePullRequest(input: {}) { id } }";
        assert_eq!(
            judged(&format!(
                "gh api repos/acme/site/issues/7/comments -f body='{mutation}'"
            )),
            vec![]
        );
        let found = judged(&format!(
            "gh api -X PUT repos/acme/site/contents/migrations/9.sql \
             -f branch=main -f message='{mutation}'"
        ));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(matches!(found[0].kind, Kind::Branch { .. }), "{found:?}");
        assert_eq!(
            judged(&format!("gh api $URL -f query='{mutation}'")).len(),
            1
        );
    }

    /// @verify=PROTMERGE.15 — a shell takes a redirection out of a command.
    #[test]
    fn a_redirection_is_no_part_of_a_command() {
        let judged = |command: &str| in_tool("", "execute_command", &json!({"command": command}));
        let merge = "https://api.github.com/repos/acme/site/pulls/7/merge";
        for command in [
            format!("curl -X PUT {merge}>/dev/null"),
            format!("curl -X PUT {merge}>>log 2>&1"),
            format!("curl -sS 2>&1 -X PUT {merge}"),
            format!("curl -sS &>log -X PUT {merge}"),
            format!("curl -sS > log -X PUT {merge}"),
            format!("curl -X PUT -d <(echo '{{}}') {merge}"),
            "gh api -X PUT repos/acme/site/pulls/7/merge>/dev/null".to_owned(),
            "gh pr merge -R acme/site 7 2>/dev/null".to_owned(),
        ] {
            let found = judged(&command);
            assert_eq!(found.len(), 1, "{command}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{command}");
            assert_eq!(found[0].repo.as_deref(), Some("acme/site"), "{command}");
        }
        let found = judged(
            "gh api -X PUT repos/acme/site/contents/migrations/9.sql -f message=m -f branch=main>log",
        );
        let kind = Kind::Branch {
            branches: vec!["main".to_owned()],
            paths: Some(vec!["migrations/9.sql".to_owned()]),
        };
        assert_eq!(
            found.iter().map(|one| &one.kind).collect::<Vec<_>>(),
            vec![&kind]
        );
        // Between double quotes a backslash stays before a letter.
        let escaped = r#"curl https://api.github.com/graphql -d "{\"query\":\"mutation {\nmergePullRequest(input: {}) { id } }\"}""#;
        assert_eq!(judged(escaped).len(), 1);
        for command in [
            "echo merged > 'gh pr merge 7'",
            "gh pr view 7 2>&1 > merge",
            "gh pr merge 7 --disable-auto",
        ] {
            assert_eq!(judged(command), vec![], "{command}");
        }
        for command in [
            "gh pr merge 7 --disable-auto=false",
            "gh pr merge 7 --body --disable-auto",
        ] {
            assert_eq!(judged(command).len(), 1, "{command}");
        }
    }

    /// @verify=PROTMERGE.25 — a branch and a file count where the request names them.
    #[test]
    fn a_write_with_its_names_in_the_address_is_judged_by_them() {
        for (url, branches, paths) in [
            (
                "https://tools.test/delete_file?repo=acme/site&branch=issue/7-lane&path=guides/a.md",
                vec!["issue/7-lane"],
                Some(vec!["guides/a.md"]),
            ),
            (
                "https://tools.test/delete_branch?repo=acme/site&branch=main",
                vec!["main"],
                None,
            ),
        ] {
            let found = in_request("DELETE", &Url::parse(url).expect("an address"), None);
            assert_eq!(found.len(), 1, "{url}: {found:?}");
            assert_eq!(found[0].repo.as_deref(), Some("acme/site"), "{url}");
            let owned = |names: Vec<&str>| names.into_iter().map(str::to_owned).collect();
            let kind = Kind::Branch {
                branches: owned(branches),
                paths: paths.map(owned),
            };
            assert_eq!(found[0].kind, kind, "{url}");
        }
        // A push that names no branch is the same request through either door.
        let push = json!({"workspace_id": "w"});
        let not_named = Kind::Branch {
            branches: vec![],
            paths: None,
        };
        for found in [
            in_tool("", "coding_action_git_push", &push),
            request("POST", "https://coding.test/api/git/push", push.clone()),
        ] {
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!(found[0].kind, not_named);
        }
        let other = request(
            "POST",
            "https://phone.test/api/push",
            json!({"title": "Hello"}),
        );
        assert_eq!(other, vec![]);
    }

    /// @verify=PROTMERGE.27 — one word that reads, or that names a pull request, does not say what
    /// an unknown tool does.
    #[test]
    fn each_step_of_an_unknown_tool_is_judged() {
        let server = "mine https://api.githubcopilot.com/mcp/";
        let arguments = json!({"owner": "acme", "repo": "site", "branch": "main",
            "path": "migrations/9.sql", "search": "a", "replace": "b"});
        for tool in [
            "search_and_replace",
            "find_and_replace",
            "get_and_transform_then_save",
        ] {
            assert_eq!(in_tool(server, tool, &arguments).len(), 1, "{tool}");
        }
        let pull = json!({"owner": "acme", "repo": "site", "pull_number": 7, "base": "main"});
        for tool in [
            "land_pull_request",
            "ship_pull_request",
            "create_and_ship_pull_request",
            "squash_pull_request",
        ] {
            let found = in_tool(server, tool, &pull);
            assert_eq!(found.len(), 1, "{tool}: {found:?}");
        }
        for tool in [
            "get_pull_request",
            "pull_request_read",
            "create_pull_request",
            "update_pull_request",
            "update_pull_request_branch",
            "request_pull_request_reviewers",
            "create_and_submit_pull_request_review",
            "pull_request_review_write",
            "search_pull_requests",
            "get_commit",
            "search_code",
        ] {
            assert_eq!(in_tool(server, tool, &pull), vec![], "{tool}");
        }
    }

    /// @verify=PROTMERGE.18 — a name with several steps merges when one of them does.
    #[test]
    fn a_later_step_that_merges_is_recognised() {
        let plain = json!({"owner": "acme", "repo": "site", "number": 7});
        for tool in [
            "create_pull_request_and_merge",
            "approve_pull_request_and_merge",
            "create_merge_request_then_merge",
            "createPullRequestAndEnqueue",
            "merge_pull_request_with_comment",
            "merge_pull_request_with_message",
        ] {
            assert_eq!(
                in_tool("", tool, &plain),
                vec![unpinned(tool.to_owned(), Some("acme/site".to_owned()))],
                "{tool}"
            );
        }
        for tool in [
            "create_merge_request",
            "create_merge_request_with_comment",
            "get_pull_request_and_merge_status",
            "merge_status_of_pull_request",
            "update_pull_request_branch",
            "list_pull_requests_or_merge_requests",
        ] {
            assert_eq!(in_tool("", tool, &plain), vec![], "{tool}");
        }
    }

    /// @verify=PROTMERGE.12 — what a file says is not a request, whatever its text is called.
    #[test]
    fn the_text_of_a_file_is_not_a_request() {
        let document = "mutation { mergePullRequest(input: {}) { clientMutationId } }";
        let fixture = r#"{"op": "pulls_merge", "repo": "a/b", "pull_number": 7}"#;
        for text in [document, fixture] {
            for name in ["text", "content"] {
                let mut edit = json!({"op": "write", "path": "tests/case.json"});
                edit[name] = json!(text);
                let mut file = json!({"path": "src/merge.graphql"});
                file[name] = json!(text);
                for body in [
                    json!({"workspace_id": "w", "ops": [edit]}),
                    json!({"kind": "test", "source": {"files": [file]}}),
                ] {
                    let found = request("POST", "https://coding.test/api/jobs", body.clone());
                    assert_eq!(found, vec![], "{body}");
                    assert_eq!(in_tool("", "run", &body), vec![], "{body}");
                }
            }
            // The same text sent to an address is a request.
            for body in [
                json!({"url": "https://api.github.com/graphql", "text": text}),
                json!({"path": "/graphql", "text": text}),
                json!({"text": text}),
            ] {
                assert_eq!(in_tool("", "run", &body).len(), 1, "{body}");
            }
        }
        // A question about a mutation is not one.
        let question = json!({"query": "where is mutation { mergePullRequest } used?"});
        assert_eq!(in_tool("", "code_search", &question), vec![]);
    }

    /// @verify=PROTMERGE.25 — a request inside a request is judged by its own body.
    #[test]
    fn a_nested_request_is_judged_by_its_own_body() {
        let route = "/repos/acme/site/contents/migrations/1.sql";
        let wrote = |branches: &[&str]| Kind::Branch {
            branches: branches.iter().map(|&branch| branch.to_owned()).collect(),
            paths: Some(vec!["migrations/1.sql".to_owned()]),
        };
        let lane = json!({"branch": "lane", "content": "eA=="});
        for (member, body, kind) in [
            ("body", lane.clone(), wrote(&["lane"])),
            ("json", lane.clone(), wrote(&["lane"])),
            ("data", json!(lane.to_string()), wrote(&["lane"])),
            ("body", json!({"content": "eA=="}), wrote(&[])),
            ("body", json!("branch: lane"), wrote(&[])),
        ] {
            let mut call = json!({"method": "PUT", "path": route});
            call[member] = body;
            let found = in_tool("", "http", &call);
            assert_eq!(found.len(), 1, "{call}: {found:?}");
            assert_eq!(found[0].kind, kind, "{call}");
        }
        // Two bodies are both read.
        let two = json!({"method": "PUT", "path": route, "body": lane, "json": {"branch": "main"}});
        let kinds: Vec<_> = in_tool("", "http", &two)
            .into_iter()
            .map(|found| found.kind)
            .collect();
        assert_eq!(kinds, vec![wrote(&["lane"]), wrote(&["main"])]);

        for path in ["/repos/acme/site", "/repositories/9"] {
            let call = json!({"method": "PATCH", "path": path, "body": {"default_branch": "lane"}});
            let found = in_tool("", "http", &call);
            assert_eq!(found.len(), 1, "{call}: {found:?}");
            assert_eq!(found[0].kind, Kind::Unpinned, "{call}");
            let call = json!({"method": "PATCH", "path": path, "body": {"homepage": "x"}});
            assert_eq!(in_tool("", "http", &call), vec![], "{call}");
        }
    }

    /// @verify=PROTMERGE.12 — only a repository on GitHub can be a protected one.
    #[test]
    fn another_git_host_is_left_alone() {
        let merge = json!({"project_id": 5, "merge_request_iid": 3});
        let write = json!({"repo": "acme/site", "branch": "main", "path": "a.md"});
        for server in [
            "git https://gitlab.com/api/mcp",
            "x https://mcp.gitlab.acme.test/",
        ] {
            assert_eq!(in_tool(server, "merge_merge_request", &merge), vec![]);
            assert_eq!(in_tool(server, "create_or_update_file", &write), vec![]);
        }
        let address = "https://gitlab.com/api/v4/projects/5/merge_requests/3/merge";
        assert_eq!(request("PUT", address, json!({})), vec![]);
        // A name alone does not prove another host.
        let found = in_tool(
            "gitlab https://tools.test/mcp",
            "merge_merge_request",
            &merge,
        );
        assert_eq!(found.len(), 1, "{found:?}");
    }

    /// @verify=PROTMERGE.15 — a change of the default branch is judged like a merge.
    #[test]
    fn a_change_of_the_default_branch_is_recognised() {
        let base = "https://api.github.com/repos/acme/site";
        let found = request("PATCH", base, json!({"default_branch": "lane"}));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].kind, Kind::Unpinned);
        assert_eq!(found[0].repo.as_deref(), Some("acme/site"));
        assert_eq!(request("PATCH", base, json!({"description": "x"})), vec![]);
        let rename = format!("{base}/branches/release%2F1/rename");
        let found = request("POST", &rename, json!({"new_name": "old"}));
        assert_eq!(found.len(), 1, "{found:?}");
        let kind = Kind::Branch {
            branches: vec!["release/1".to_owned()],
            paths: None,
        };
        assert_eq!(found[0].kind, kind);
    }
}

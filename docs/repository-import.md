# Rebuilding from a public repository

Open **Make my own version → Repository**. Choose **Deep** only when you trust the source and have permission to share it. This setting applies to the whole app. Switch back to **Clean room** after using it if that is your usual mode.

Paste a public project root URL such as `https://github.com/sindresorhus/decamelize`. Select **Build with**, then **Check repository**. This downloads the default branch at a specific commit. Check the reported license and file coverage. The license is repository metadata, which may omit file-specific terms. Confirm permission, describe the changes you want, and choose **Start**. A new workspace holds the reference in `reference/repository.json` and the result in `app/`. Changing the URL or leaving Deep mode discards the review.

Until confirmation, the source stays in memory. If the review changes before confirmation, the saved project stays visible but locked. A change after confirmation can stop launch but cannot undo publication of the approved files. Craft Anything refuses builds, questions and duplication for that import. Check the repository again and start a fresh import. New imports save the selected builder, including when you use the default. To change the recipient or restore an older import without a project identifier or approval, open the project in Deep mode. In **Repository AI**, select **Approve sharing with** followed by the new builder’s name. Wait for confirmation before choosing **Continue**. A start requested while approval is being saved will not run automatically. Neither an automation tool nor a backend override can approve another recipient.

The same import is available to a person running the CLI. Check the repository, commit and builder in the desktop confirmation dialog. Approval shares the filtered reference with that builder. Keep the matching desktop executable beside the CLI. On Linux the dialog also requires `zenity`. This requires an interactive desktop and cannot be combined with `--unattended`. The dialog guards against accidental automation. It cannot protect against a process that controls your desktop or replaces system tools.

```sh
craft-anything-cli rebuild --deep --repository --build-with Python \
  https://github.com/sindresorhus/decamelize \
  'Build a Python version that converts a batch of names at once.'
```

The importer uses no sign-in, follows no redirects and never executes or unpacks downloaded paths. The selected builder can run commands and may send source to its provider. Its instructions to treat the snapshot as untrusted data are not a sandbox. Review the project before using it. No secrets scanner is provided.

Limits are 20 MiB per archive, 25,000 entries, 256 KiB per text file and 4 MiB of filtered text and paths. Only selected UTF-8 source and documentation types are included. Hidden paths, common dependency directories, binary files and symlinks are skipped. There is no branch selection, submodule checkout, LFS download, Git sync or automatic equivalence check. Large projects can exceed the builder's context. A successful import does not guarantee a successful build.

## Project access and automation

Repository projects require Deep mode for both builds and project questions. A new review replaces any earlier permission, even if it resolves to the same commit. Changing the mode cannot withdraw content already sent to a provider.

Use a version that understands the repository marker in manifest version 12. Earlier clients cannot open these new imports. Projects from the initial prototype should be reimported before sharing them with anyone using an older client. Saving an ordinary project with this build also updates its manifest version, so older clients may open it read-only.

The desktop and a directly invoked CLI are the supported entry points. The headless parity table records CLI coverage only. No MCP tool can authorize a repository import. A future tool needs a way for the operator to approve the exact snapshot and the provider that will receive it.

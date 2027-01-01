# Excel add-in

See [the worksheet guide](../docs/excel.md) for installation, functions and errors.
The add-in calls the JavaScript wrapper over the WebAssembly dispatcher.
The scalar Zuber constant cannot be requested through that dispatcher because its function table
has no entry point for the constant; see [language coverage](../docs/language-coverage.md).

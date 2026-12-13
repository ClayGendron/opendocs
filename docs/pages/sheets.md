# Sheets and formulas

[Open the estuary workbook](../../spec/examples/estuary-sheets.html). Switch to Summary and click B2 to see the formula behind 22 parts per thousand. Select Salinity from the names menu to return to the measurements.

## Start a workbook

In a POSIX shell, create a workbook and fill a rectangle. The first tab is called Sheet1. Single quotes keep the shell from interpreting the formula or JSON.

```sh
opendocs create survey.html --type sheet --title "Estuary log"
opendocs tab survey.html --rename Sheet1 --name Survey
opendocs set-range survey.html A1:B4 --values '[["Site","Salinity"],["Mouth",26],["Marsh",14],["Bridge",4]]'
opendocs define survey.html Salinity --range 'Survey!B2:B4'
opendocs tab survey.html --name Summary
opendocs set survey.html 'Summary!A1' --value "Range"
opendocs set survey.html 'Summary!B1' --formula '=MAX(Salinity)-MIN(Salinity)'
opendocs --json get survey.html 'Summary!A1:B1'
```

`get` returns the two values **Range** and **22**. JSON also includes raw inputs, the tab ID, and names for that tab. Change the bridge reading and check the new result.

```sh
opendocs set survey.html 'Survey!B4' --value 6
opendocs get survey.html Salinity
opendocs get survey.html 'Summary!B1'
opendocs export survey.html --tab Survey --out survey.csv
opendocs validate survey.html
opendocs render survey.html --out survey.png
```

Expect **20** in Summary. The CSV contains displayed values only. Choose a fresh path for each export. Keep the HTML for formulas and the other tabs.

## Edit in bulk

A range must exactly match its matrix. Use `--input rows.json` in place of `--values` for large arrays. Each inner array supplies one row. A string starting with `=` is a formula. Prefix literal formula-like text with an apostrophe in matrices. A null or empty string clears the cell. One failed edit leaves the file unchanged.

Each tab supports A1 through IV10000. Tab names begin with a letter and can contain up to 31 ASCII letters, digits, spaces or underscores. Quote names with spaces in formulas, as in `='June survey'!B2`. Use `undefine survey.html Salinity` to remove a name. `drop-tab survey.html Summary` deletes that entire tab. Removing a referenced name or tab can leave formula errors. Keep at least one tab.

## Read offline

Navigate with the arrows, Page Up and Page Down. Type an address or a named range in the box on the left. Ctrl+End jumps to the last used corner. The formula bar shows the saved input for a selected cell. Try `=SUM(Salinity)` in the calculator below the grid. This temporary calculation leaves the file unchanged.

The browser calculator supports numeric cells, references, named ranges, parentheses, arithmetic and SUM, COUNT, AVERAGE, MIN and MAX. Use the CLI or desktop editor to save changes. Both use IronCalc and recalculate the entire workbook. A file stores inputs and calculated values together, so even a browser without JavaScript can display the first 200 rows and 16 columns of each tab. See the [proposed workbook profile](../../spec/interactive.md) for the storage rules.

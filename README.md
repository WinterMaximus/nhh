<div align="center">
  <h1>nhh</h1>
  <h3>A small cli-wrapper for managing NixOS configurations and devshells</h3>
</div>

## Usage:

- Set `NHH_NIXOS_DIR` to the directory where your nixos config lives. Defaults to `/etc/nixos`

- Set `NHH_DEVSHELLS_DIR` to the directory your devshell initialization scripts

- Ensure everything in [requirements](#requirements) is set

## Requirements

### Nixos config management:

| **Required**    | - `NHH_NIXOS_DIR` set<br/> - `nh` installed                                                  |
| --------------- |:--------------------------------------------------------------------------------------------:|
| **Recommended** | - **`git` installed<br/>- `alejandra` installed <br/>(Customizable formatter coming soon!)** |

### Devshells:

| **Required**    | - `NH_DEVSHELLS_DIR` set<br/>- The directory should be populated with executable `.sh` files that initialize different devshells of your choice |
| --------------- |:-----------------------------------------------------------------------------------------------------------------------------------------------:|
| **Recommended** | **-**                                                                                                                                           |

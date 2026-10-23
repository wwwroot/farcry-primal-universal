# Far Cry Primal Engine Architecture & Patch Notes

Technical analysis and runtime patch specifications for *Far Cry Primal* (Dunia Engine 2, x64).

---

## 1. Survivor Mode Minimap Gating

The game determines Survivor Mode status via `bIsInPrimalMode()` (`0x144738B10`, reading offset `+0x72`). Several engine routines gate HUD and gameplay elements based on this evaluation:

### 1.1 `IsMinimapEnabled()` (`0x14486BE30`)
- **Signature**: `53 48 83 EC 20 48 89 CB 84 D2 75 34`
- **Default**: Checks `bIsInPrimalMode()`. If `1` (Survivor), returns `0` (`FALSE`). Otherwise reads `UIProfile.MapIndicatorEnabled` (`[rbx + 0xE4]`).
- **Patch**: Changes conditional branch at offset `+0x33` (`74 0B` -> `EB 0B`) to execute normal profile evaluation regardless of mode.

### 1.2 `IsMinimapOpacityAllowed()` (`0x14486BE90`)
- **Signature**: `53 48 83 EC 20 48 89 CB 84 D2 75 31`
- **Default**: Enforces opacity reduction in Survivor Mode.
- **Patch**: Changes branch at `+0x33` (`74 08` -> `EB 08`) to use standard opacity.

### 1.3 `IsMinimapHostilesAllowed()` (`0x14486BEE0`)
- **Signature**: `53 48 83 EC 20 48 89 CB 84 D2 75 32`
- **Default**: Blocks hostile icons on the minimap in Survivor Mode.
- **Patch**: Changes branch at `+0x33` (`74 09` -> `EB 09`) to allow standard icon rendering.

### 1.4 `IsPlayerTrailAllowed()` (`0x14486BF30`)
- **Signature**: `48 83 EC 28 84 D2 74 07 30 C0 48 83 C4 28 C3`
- **Default**: Returns `0` in Survivor Mode, which also gates the skill progression evaluator at `0x144D21410`.
- **Patch**: Clears the survivor flag register at `+0x36` (`0F B6 D0` -> `31 D2 90`). Unlocks previously disabled skills, including "Show Plants" (`FLAG_PlantsOnMinimap`).

---

## 2. HUD Runtime Update Pipeline

The per-frame HUD update manager (`0x145138120`) invokes the Scaleform/Flash minimap component:

### 2.1 Component Gate (`0x1451381B6`)
- **Signature**: `0F B6 88 9B 01 00 00 88 8B 88 13 00 00`
- **Default**: In Survivor Mode, `[rax + 0x19B]` yields `0`, clearing `[rbx + 0x1388]` (active HUD component).
- **Patch**: Replaces `movzx ecx, [rax+0x19B]` with `mov ecx, 1; nop; nop` (`B9 01 00 00 00 90 90`), writing `1` to `[rbx + 0x1388]`.

### 2.2 Skip Bypass (`0x1451381D4`)
- **Patch**: Changes `75 09` (`jne +9`) to `EB 09` (`jmp +9`), bypassing the branch that skips the frame renderer (`call 0x1451D45E0`).
- **Safety**: Branch `je 0x145138270` (`74 78`) at `+0x1F6` is preserved so the update loop safely skips deallocated renderers during player death and menu transitions.

---

## 3. Startup Skip

### 3.1 Initial Screens Evaluator (`0x144BC6F60`)
- **Signature**: `0F B6 81 A1 00 00 00 C3` (`movzx eax, byte ptr [rcx + 0xA1]; ret`)
- **Default**: Returns `1` (`true`), queuing the Ubisoft logo video, AutoSave warning, and epilepsy warning.
- **Patch**: Replaced with `xor eax, eax; ret` (`31 C0 C3`). The engine takes its internal skip branch (`0x144DED31A`), bypassing the startup video queue.

### 3.2 Primal Short Logo Handler (`0x1452CB8B0`)
- **Signature**: `57 48 83 EC 50 80 79 11 00 48 89 CF 75 7B`
- **Default**: Checks `[rcx + 0x11]`. If `0`, plays `FCC_LogoShort_WSound.bik`.
- **Patch**: Sets completion flag directly (`mov byte ptr [rcx + 0x11], 1; ret`: `C6 41 11 01 C3`).

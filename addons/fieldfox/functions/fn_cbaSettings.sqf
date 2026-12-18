[
    "FF_setting_scale",
    "SLIDER",
    ["Display Scale", "Size of the interactive FieldFox window (fraction of screen height)"],
    "FieldFox N9918A",
    [0.20, 2.0, 0.90, 2],
    0,
    { if (hasInterface) then { [] call FF_fnc_applyLayout; }; }
] call CBA_fnc_addSetting;

[
    "FF_setting_dockScale",
    "SLIDER",
    ["Docked Scale", "Size of the docked FieldFox HUD in the screen corner"],
    "FieldFox N9918A",
    [0.10, 1.25, 0.38, 2],
    0,
    { if (hasInterface) then { [] call FF_fnc_applyLayout; }; }
] call CBA_fnc_addSetting;

[
    "FF_setting_dockCorner",
    "LIST",
    ["Dock Corner", "Screen corner used when right-clicking the device to dock"],
    "FieldFox N9918A",
    [[0, 1, 2, 3], ["Top-Right", "Bottom-Right", "Bottom-Left", "Top-Left"], 1],
    0,
    { if (hasInterface) then { [] call FF_fnc_applyLayout; }; }
] call CBA_fnc_addSetting;

[
    "FF_setting_theme",
    "LIST",
    ["Display Theme", "LCD color palette preset"],
    "FieldFox N9918A",
    [[0, 1, 2, 3, 4], ["Indoor", "Outdoor Dusk", "Outdoor Clouds", "Outdoor Sun", "Night Vision"], 0],
    0,
    { if (hasInterface) then { ["CONFIG"] call FF_fnc_uiHandler; }; }
] call CBA_fnc_addSetting;

[
    "FF_setting_volume",
    "SLIDER",
    ["Audio Volume (%)", "Key click, alert beep, and RF demodulation volume"],
    "FieldFox N9918A",
    [0, 100, 65, 0],
    0,
    { if (hasInterface) then { ["CONFIG"] call FF_fnc_uiHandler; }; }
] call CBA_fnc_addSetting;

[
    "FF_setting_scanRange",
    "SLIDER",
    ["RF Scan Range (m)", "Maximum detection range for EW emitters in meters"],
    "FieldFox N9918A",
    [1000, 50000, 30000, 0],
    0
] call CBA_fnc_addSetting;

[
    "FF_setting_ambientNoise",
    "SLIDER",
    ["Ambient RF Noise Offset (dB)", "Shifts the analyzer noise floor up/down to simulate urban or hostile EW environments"],
    "FieldFox N9918A",
    [-10, 35, 0, 1],
    1
] call CBA_fnc_addSetting;

[
    "FF_setting_requireToolKit",
    "CHECKBOX",
    ["Require ToolKit for RF Repair", "If checked, players need a ToolKit to repair damaged vehicle RF antennas/coax"],
    "FieldFox N9918A",
    true,
    1
] call CBA_fnc_addSetting;

[
    "FF_setting_batteryDrain",
    "SLIDER",
    ["Battery Drain Rate (%/min)", "How fast the FieldFox battery drains while powered on (0 disables drain)"],
    "FieldFox N9918A",
    [0.0, 5.0, 0.4, 2],
    1
] call CBA_fnc_addSetting;

if (!hasInterface) exitWith {};
if (!isNil "CBA_fnc_addPerFrameHandler") then {
    [{ [] call FF_fnc_updateJammers; }, 1.0, []] call CBA_fnc_addPerFrameHandler;
};


[
    "FieldFox N9918A",
    "FF_key_toggleDock",
    ["Open / Undock FieldFox", "Opens the FieldFox or switches between docked HUD and interactive mode"],
    {
        if ("Item_FieldFox_N9918A" in (items player)) then {
            ["TOGGLE"] call FF_fnc_uiHandler;
        };
    },
    {},
    [0xC7, [false, false, false]]
] call CBA_fnc_addKeybind;

[
    "FieldFox N9918A",
    "FF_key_toggleAntenna",
    ["Toggle Omni / Directional Antenna", "Switches between omnidirectional whip and directional DF antenna for fox-hunting"],
    {
        if ("Item_FieldFox_N9918A" in (items player)) then {
            private _on = !(missionNamespace getVariable ["FF_dirAntennaActive", false]);
            missionNamespace setVariable ["FF_dirAntennaActive", _on];
            hint format ["FieldFox Antenna: %1", ["OMNI (0 dBi)", "DIRECTIONAL (+9 dBi)"] select _on];
        };
    },
    {},
    [0xCF, [false, false, false]]
] call CBA_fnc_addKeybind;

if (!isNil "TFAR_fnc_addEventHandler") then {
    ["FF_TFAR_Tangent", "OnTangent", {
        params ["_unit", "_radio", "_radioType", "_additional", "_buttonDown"];
        if (_unit != player) exitWith {};
        private _now = diag_tickTime;
        private _last = uiNamespace getVariable ["FF_LastTxBroadcast", -1];
        if (_buttonDown && { (_now - _last) < 0.15 }) exitWith {};
        uiNamespace setVariable ["FF_LastTxBroadcast", _now];

        if (_buttonDown) then {
            private _freq = 0;
            private _pwr = 37;
            private _tag = "TFAR_SW";

            if (_radioType == 0) then {
                _pwr = 37;
                if (_additional && { !isNil "TFAR_fnc_getAdditionalSwChannel" } && { !isNil "TFAR_fnc_getChannelFrequency" }) then {
                    private _ch = _radio call TFAR_fnc_getAdditionalSwChannel;
                    if (!isNil "_ch" && { _ch >= 0 }) then {
                        private _fStr = [_radio, _ch + 1] call TFAR_fnc_getChannelFrequency;
                        _freq = if (_fStr isEqualType "") then { parseNumber _fStr } else { _fStr };
                        _tag = "TFAR_SW_ADD";
                    };
                };
                if (_freq <= 0) then {
                    private _fStr = _radio call TFAR_fnc_getSwFrequency;
                    _freq = if (_fStr isEqualType "") then { parseNumber _fStr } else { _fStr };
                    _tag = "TFAR_SW";
                };
            } else {
                _pwr = 43;
                if (_additional && { !isNil "TFAR_fnc_getAdditionalLrChannel" } && { !isNil "TFAR_fnc_getChannelFrequency" }) then {
                    private _ch = _radio call TFAR_fnc_getAdditionalLrChannel;
                    if (!isNil "_ch" && { _ch >= 0 }) then {
                        private _fStr = [_radio, _ch + 1] call TFAR_fnc_getChannelFrequency;
                        _freq = if (_fStr isEqualType "") then { parseNumber _fStr } else { _fStr };
                        _tag = "TFAR_LR_ADD";
                    };
                };
                if (_freq <= 0) then {
                    private _fStr = _radio call TFAR_fnc_getLrFrequency;
                    _freq = if (_fStr isEqualType "") then { parseNumber _fStr } else { _fStr };
                    _tag = "TFAR_LR";
                };
            };

            if (_freq > 0) then {
                _unit setVariable ["FF_TFAR_TxData", [_freq, _pwr, _tag], true];
            };
        } else {
            _unit setVariable ["FF_TFAR_TxData", nil, true];
        };
    }] call TFAR_fnc_addEventHandler;
};

if (!isNil "ace_interact_menu_fnc_createAction" && { !isNil "ace_interact_menu_fnc_addActionToClass" }) then {
    private _actConnect = [
        "FieldFox_ConnectDUT",
        "Connect FieldFox RF Test Cable",
        "\fieldfox\data\icon_fieldfox_ca.paa",
        { [_target, true] call FF_fnc_connectDut; },
        { ("Item_FieldFox_N9918A" in (items _player)) && { (uiNamespace getVariable ["FF_DUT_Target", objNull]) != _target } }
    ] call ace_interact_menu_fnc_createAction;

    private _actDisconnect = [
        "FieldFox_DisconnectDUT",
        "Disconnect FieldFox RF Test Cable",
        "\fieldfox\data\icon_fieldfox_ca.paa",
        { [_target, false] call FF_fnc_connectDut; },
        { (uiNamespace getVariable ["FF_DUT_Target", objNull]) == _target }
    ] call ace_interact_menu_fnc_createAction;

    private _actRepair = [
        "FieldFox_RepairRF",
        "Repair RF Antenna / Coax",
        "\fieldfox\data\icon_fieldfox_ca.paa",
        { [_target, _player] call FF_fnc_repairVehicleRF; },
        { ((_target getVariable ["FF_RF_Health", 1.0]) < 0.99) && { ("ToolKit" in (items _player)) || !(missionNamespace getVariable ["FF_setting_requireToolKit", true]) } }
    ] call ace_interact_menu_fnc_createAction;

    {
        [_x, 0, ["ACE_MainActions"], _actConnect, true] call ace_interact_menu_fnc_addActionToClass;
        [_x, 0, ["ACE_MainActions"], _actDisconnect, true] call ace_interact_menu_fnc_addActionToClass;
        [_x, 0, ["ACE_MainActions"], _actRepair, true] call ace_interact_menu_fnc_addActionToClass;
    } forEach ["LandVehicle", "Air", "Ship"];
};

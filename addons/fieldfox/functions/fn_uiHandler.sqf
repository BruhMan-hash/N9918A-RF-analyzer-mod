if (!hasInterface) exitWith {};
params [["_arg", "", [""]], ["_p1", 0]];

if (_arg == "CONFIG") exitWith {
    private _theme = missionNamespace getVariable ["FF_setting_theme", 0];
    private _vol = missionNamespace getVariable ["FF_setting_volume", 65];
    "fieldfox" callExtension ["set_config", [_theme, _vol]];
};

if (_arg == "MOUSEDOWN") exitWith {
    private _btn = _p1;
    if (_btn == 1) exitWith {
        uiNamespace setVariable ["FF_SavedMousePos", getMousePosition];
        uiNamespace setVariable ["FF_Dragging", false];
        uiNamespace setVariable ["FF_IsDocked", true];
        closeDialog 0;
        "FF_DockedLayer" cutRsc ["RscFieldFoxDocked", "PLAIN", 0, false];
        true
    };
    if (_btn == 0) then {
        (getMousePosition) params ["_mx", "_my"];
        private _bounds = uiNamespace getVariable ["FF_Bounds", [0,0,0,0]];
        _bounds params ["_bx", "_by", "_bw", "_bh"];
        if (_mx >= _bx && _mx <= (_bx + _bw) && _my >= _by && _my <= (_by + _bh)) then {
            uiNamespace setVariable ["FF_Dragging", true];
            uiNamespace setVariable ["FF_DragOffset", [_mx - _bx, _my - _by]];
        };
    };
    false
};

if (_arg == "MOUSEMOVE") exitWith {
    if (uiNamespace getVariable ["FF_Dragging", false]) then {
        // Clear drag state if mouse button was released while alt-tabbed / unfocused
        if (!isGameFocused || { (inputMouse 0) <= 0 } || { isNull (uiNamespace getVariable ["FF_Display", displayNull]) }) exitWith {
            uiNamespace setVariable ["FF_Dragging", false];
        };
        (getMousePosition) params ["_mx", "_my"];
        private _off = uiNamespace getVariable ["FF_DragOffset", [0, 0]];
        uiNamespace setVariable ["FF_CustomPos", [_mx - (_off select 0), _my - (_off select 1)]];
        [] call FF_fnc_applyLayout;
    };
    false
};

if (_arg == "MOUSEUP") exitWith {
    if (_p1 == 0) then {
        uiNamespace setVariable ["FF_Dragging", false];
    };
    false
};

if (_arg == "CLOSE_DOCKED") exitWith {
    uiNamespace setVariable ["FF_IsDocked", false];
    "FF_DockedLayer" cutText ["", "PLAIN"];
    "fieldfox" callExtension ["set_active", [false]];
};

if (_arg == "TOGGLE") exitWith {
    if (!isNull (uiNamespace getVariable ["FF_Display", displayNull])) exitWith {
        uiNamespace setVariable ["FF_SavedMousePos", getMousePosition];
        uiNamespace setVariable ["FF_Dragging", false];
        uiNamespace setVariable ["FF_IsDocked", true];
        closeDialog 0;
        "FF_DockedLayer" cutRsc ["RscFieldFoxDocked", "PLAIN", 0, false];
    };
    if (!isNull (uiNamespace getVariable ["FF_DockedDisplay", displayNull])) exitWith {
        uiNamespace setVariable ["FF_IsDocked", false];
        "FF_DockedLayer" cutText ["", "PLAIN"];
        [] call FF_fnc_uiHandler;
    };
    [] call FF_fnc_uiHandler;
};

if (_arg == "KNOB_CW" || _arg == "KNOB_CCW") exitWith {
    "fieldfox" callExtension ["btn", [_arg]];
    private _step = if (_arg == "KNOB_CW") then { 15 } else { -15 };
    private _angle = (uiNamespace getVariable ["FF_KnobAngle", 0]) + _step;
    uiNamespace setVariable ["FF_KnobAngle", _angle];
    private _disp = uiNamespace getVariable ["FF_Display", displayNull];
    if (!isNull _disp) then {
        private _kCtrl = _disp displayCtrl 246;
        if (!isNull _kCtrl) then { _kCtrl ctrlSetAngle [_angle, 0.5, 0.5]; };
    };
    private _dockDisp = uiNamespace getVariable ["FF_DockedDisplay", displayNull];
    if (!isNull _dockDisp) then {
        private _kDock = _dockDisp displayCtrl 246;
        if (!isNull _kDock) then { _kDock ctrlSetAngle [_angle, 0.5, 0.5]; };
    };
};

if (_arg != "") exitWith {
    "fieldfox" callExtension ["btn", [_arg]];
};

if (!isNull (uiNamespace getVariable ["FF_DockedDisplay", displayNull])) then {
    uiNamespace setVariable ["FF_IsDocked", false];
    "FF_DockedLayer" cutText ["", "PLAIN"];
};

if (!isNull (uiNamespace getVariable ["FF_Display", displayNull])) exitWith {};

private _bat = uiNamespace getVariable ["FF_BatteryPct", 100.0];
"fieldfox" callExtension ["set_active", [_bat > 0]];
if (_bat <= 0) then {
    hint "FieldFox battery depleted. Swap in a spare battery via ACE Self-Interaction.";
};
createDialog "RscDisplayFieldFox";
private _dispNew = uiNamespace getVariable ["FF_Display", displayNull];
if (!isNull _dispNew) then {
    private _kCtrl = _dispNew displayCtrl 246;
    if (!isNull _kCtrl) then { _kCtrl ctrlSetAngle [uiNamespace getVariable ["FF_KnobAngle", 0], 0.5, 0.5]; };
};
private _savedMouse = uiNamespace getVariable ["FF_SavedMousePos", []];
if (_savedMouse isNotEqualTo []) then {
    setMousePosition _savedMouse;
};

if (!(missionNamespace getVariable ["FF_HasBootedOnce", false])) then {
    missionNamespace setVariable ["FF_HasBootedOnce", true];
    // Reset to clean boot animation + default preset and apply CBA defaults once per session
    "fieldfox" callExtension ["set_power", [false]];
    "fieldfox" callExtension ["set_power", [true]];
    ["CONFIG"] call FF_fnc_uiHandler;
};

if ((missionNamespace getVariable ["FF_TickEH", -1]) < 0) then {
    private _eh = addMissionEventHandler ["EachFrame", {
        private _disp = uiNamespace getVariable ["FF_Display", displayNull];
        private _dockDisp = uiNamespace getVariable ["FF_DockedDisplay", displayNull];
        if (
            isNull _disp &&
            { isNull _dockDisp } &&
            { !(uiNamespace getVariable ["FF_IsDocked", false]) }
        ) exitWith {
            removeMissionEventHandler ["EachFrame", _thisEventHandler];
            missionNamespace setVariable ["FF_TickEH", -1];
            uiNamespace setVariable ["FF_Dragging", false];
            "fieldfox" callExtension ["set_active", [false]];
        };
        // Pause tick/drag cleanly while alt-tabbed so Arma doesn't fight Windows cursor
        if (!isGameFocused) exitWith {
            uiNamespace setVariable ["FF_Dragging", false];
        };
        // Clear stale drag flag if player released mouse button outside dialog
        if ((uiNamespace getVariable ["FF_Dragging", false]) && { (inputMouse 0) <= 0 || isNull _disp }) then {
            uiNamespace setVariable ["FF_Dragging", false];
        };
        // Hide docked FieldFox while Zeus, ACE Arsenal, or Virtual Arsenal is open
        private _hideOverlay =
            !isNull (findDisplay 312) ||
            { !isNull (uiNamespace getVariable ["ace_arsenal_display", displayNull]) } ||
            { !isNull (uiNamespace getVariable ["RscDisplayArsenal", displayNull]) };
        if (!isNull _dockDisp) then {
            private _vis = !_hideOverlay;
            private _c100 = _dockDisp displayCtrl 100;
            private _c101 = _dockDisp displayCtrl 101;
            private _c246 = _dockDisp displayCtrl 246;
            if (!isNull _c100) then { _c100 ctrlShow _vis; };
            if (!isNull _c101) then { _c101 ctrlShow _vis; };
            if (!isNull _c246) then { _c246 ctrlShow _vis; };
        };
        if (_hideOverlay && { !isNull _disp }) then {
            closeDialog 0;
        };
        // Skip ticking when hidden behind Zeus / Arsenal
        if (_hideOverlay) exitWith {};
        private _now = diag_tickTime;
        private _lastTick = missionNamespace getVariable ["FF_LastTickTime", 0];
        private _minInterval = if (isNull _disp) then { 0.08 } else { 0.033 };
        if ((_now - _lastTick) < _minInterval) exitWith {};
        private _dt = (_now - _lastTick) min 0.12;
        missionNamespace setVariable ["FF_LastTickTime", _now];
        "fieldfox" callExtension ["tick", [_dt]];
    }];
    missionNamespace setVariable ["FF_TickEH", _eh];
};

if (!(missionNamespace getVariable ["FF_ScanRunning", false])) then {
    missionNamespace setVariable ["FF_ScanRunning", true];
    missionNamespace setVariable ["FF_LastScanTime", diag_tickTime];
    [] spawn {
        while {
            (!isNull (uiNamespace getVariable ["FF_Display", displayNull])) ||
            { !isNull (uiNamespace getVariable ["FF_DockedDisplay", displayNull]) } ||
            { uiNamespace getVariable ["FF_IsDocked", false] }
        } do {
            private _hideOverlay =
                !isNull (findDisplay 312) ||
                { !isNull (uiNamespace getVariable ["ace_arsenal_display", displayNull]) } ||
                { !isNull (uiNamespace getVariable ["RscDisplayArsenal", displayNull]) };
            if (!_hideOverlay) then {
                [] call FF_fnc_scanEnvironment;
            };
            uiSleep (if (isNull (uiNamespace getVariable ["FF_Display", displayNull])) then { 0.25 } else { 0.1 });
        };
        missionNamespace setVariable ["FF_ScanRunning", false];
    };
};

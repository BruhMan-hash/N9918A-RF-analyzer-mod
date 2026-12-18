class CfgPatches
{
    class fieldfox_n9918a
    {
        name = "Keysight FieldFox N9918A";
        author = "FieldFox Dev";
        units[] = {"FF_Module_EW_Emitter", "FF_Module_EW_Jammer"};
        weapons[] = {"Item_FieldFox_N9918A", "Item_FieldFox_Battery"};
        requiredVersion = 2.22;
        requiredAddons[] = {"A3_Data_F", "A3_Modules_F", "A3_Modules_F_Curator", "ace_interact_menu", "ace_interaction", "cba_main"};
    };
};

class Extended_PreInit_EventHandlers
{
    class fieldfox_n9918a
    {
        init = "[] call FF_fnc_cbaSettings;";
    };
};

class Extended_InitPost_EventHandlers
{
    class LandVehicle
    {
        class FF_VehicleRF { init = "_this call FF_fnc_initVehicleRF;"; };
    };
    class Air
    {
        class FF_VehicleRF { init = "_this call FF_fnc_initVehicleRF;"; };
    };
    class Ship
    {
        class FF_VehicleRF { init = "_this call FF_fnc_initVehicleRF;"; };
    };
};

class CfgFactionClasses
{
    class NO_CATEGORY;
    class FF_EW_Category : NO_CATEGORY
    {
        displayName = "FieldFox EW / RF";
    };
};

class CfgFunctions
{
    class FF
    {
        class FieldFox
        {
            file = "\fieldfox\functions";
            class applyLayout {};
            class cbaSettings {};
            class connectDut {};
            class initVehicleRF {};
            class moduleEmitter {};
            class moduleJammer {};
            class registerEmitter {};
            class updateJammers {};
            class removeEmitter {};
            class repairVehicleRF {};
            class scanEnvironment {};
            class swapBattery {};
            class uiHandler {};
        };
    };
};

class CfgWeapons
{
    class CBA_MiscItem;
    class CBA_MiscItem_ItemInfo;

    class Item_FieldFox_N9918A : CBA_MiscItem
    {
        scope = 2;
        displayName = "Keysight N9918A FieldFox";
        descriptionShort = "26.5 GHz Microwave & Spectrum Analyzer";
        picture = "\fieldfox\data\icon_fieldfox_ca.paa";
        model = "\fieldfox\data\fieldfox_n9918a.p3d";
        class ItemInfo : CBA_MiscItem_ItemInfo
        {
            mass = 32;
        };
    };

    class Item_FieldFox_Battery : CBA_MiscItem
    {
        scope = 2;
        displayName = "FieldFox Li-Ion Spare Battery";
        descriptionShort = "Replacement 14.4V battery pack for the Keysight N9918A FieldFox";
        picture = "\fieldfox\data\Item_FieldFox_Battery_ca.paa";
        model = "\A3\Structures_F_Heli\Items\Electronics\Tablet_01_F.p3d";
        class ItemInfo : CBA_MiscItem_ItemInfo
        {
            mass = 8;
        };
    };
};



class CfgVehicles
{
    class Logic;
    class Module_F : Logic
    {
        class AttributesBase
        {
            class Default;
            class Edit;
            class Checkbox;
            class Combo;
            class ModuleDescription;
        };
        class ModuleDescription;
    };

    class FF_Module_EW_Emitter : Module_F
    {
        scope = 2;
        scopeCurator = 2;
        curatorCanAttach = 1;
        displayName = "FieldFox EW / RF Emitter";
        icon = "\fieldfox\data\icon_fieldfox_ca.paa";
        category = "FF_EW_Category";
        function = "FF_fnc_moduleEmitter";
        functionPriority = 1;
        isGlobal = 1;
        isTriggerActivated = 0;
        isDisposable = 0;

        class Attributes : AttributesBase
        {
            class Preset : Combo
            {
                property = "FF_Module_EW_Emitter_Preset";
                displayName = "Signal Preset";
                tooltip = "Select a built-in signal profile (overrides manual Freq/Power/BW/Modulation) or Custom";
                typeName = "STRING";
                defaultValue = """CUSTOM""";
                class Values
                {
                    class Custom     { name = "Custom (Use Manual Values)"; value = "CUSTOM"; };
                    class Bluetooth  { name = "Bluetooth (2.402 GHz, FHSS, 4 dBm)"; value = "BLUETOOTH"; };
                    class Wifi24     { name = "WiFi 2.4 GHz (Ch 6, 20 MHz, 20 dBm)"; value = "WIFI_24"; };
                    class Wifi5      { name = "WiFi 5 GHz (Ch 36, 40 MHz, 23 dBm)"; value = "WIFI_5"; };
                    class CellTower  { name = "Cell Tower LTE (1930 MHz, 20 MHz, 46 dBm)"; value = "CELL_TOWER"; };
                };
            };
            class FrequencyMHz : Edit
            {
                property = "FF_Module_EW_Emitter_Freq";
                displayName = "Frequency (MHz)";
                tooltip = "Center frequency of the RF emitter in MHz (e.g. 156.5, 433.9, 2400)";
                typeName = "NUMBER";
                defaultValue = "156.5";
            };
            class PowerDbm : Edit
            {
                property = "FF_Module_EW_Emitter_Power";
                displayName = "TX Average Power (dBm)";
                tooltip = "Average transmit power in dBm (e.g. 37 = 5 W, 43 = 20 W, 50 = 100 W)";
                typeName = "NUMBER";
                defaultValue = "40";
            };
            class PowerPeakDbm : Edit
            {
                property = "FF_Module_EW_Emitter_PowerPeak";
                displayName = "TX Peak Power (dBm)";
                tooltip = "Peak burst/pulse transmit power in dBm (must be >= Average)";
                typeName = "NUMBER";
                defaultValue = "46";
            };
            class PowerMinDbm : Edit
            {
                property = "FF_Module_EW_Emitter_PowerMin";
                displayName = "TX Min Power (dBm)";
                tooltip = "Minimum carrier/idle transmit power in dBm (must be <= Average)";
                typeName = "NUMBER";
                defaultValue = "32";
            };
            class BandwidthMHz : Edit
            {
                property = "FF_Module_EW_Emitter_BW";
                displayName = "Bandwidth (MHz)";
                tooltip = "Occupied RF bandwidth in MHz (e.g. 0.025 FM, 2.0 jammer/OFDM)";
                typeName = "NUMBER";
                defaultValue = "2.0";
            };
            class EmitterType : Combo
            {
                property = "FF_Module_EW_Emitter_Type";
                displayName = "Modulation / Label";
                tooltip = "Signal modulation displayed and demodulated by the FieldFox";
                typeName = "STRING";
                defaultValue = """EW_JAMMER""";
                class Values
                {
                    class Jammer { name = "Wideband Jammer / OFDM"; value = "EW_JAMMER"; };
                    class Radar  { name = "Pulsed Radar"; value = "RADAR"; };
                    class Fhss   { name = "FHSS Frequency Hopper"; value = "FHSS"; };
                    class Wifi   { name = "WiFi / OFDM"; value = "WIFI"; };
                    class Lte    { name = "Cell Tower / LTE"; value = "LTE"; };
                    class Fm     { name = "FM Voice / Beacon"; value = "FM"; };
                    class Cw     { name = "CW Carrier"; value = "CW"; };
                };
            };
            class Active : Checkbox
            {
                property = "FF_Module_EW_Emitter_Active";
                displayName = "Active on Start";
                tooltip = "If unchecked, enable later via FF_fnc_registerEmitter or setVariable";
                typeName = "BOOL";
                defaultValue = "true";
            };
            class ModuleDescription : ModuleDescription {};
        };

        class ModuleDescription : ModuleDescription
        {
            description = "Broadcasts an RF emitter detectable by the Keysight N9918A FieldFox. Sync to an object/vehicle in Eden or attach in Zeus to make it mobile.";
        };
    };

    class FF_Module_EW_Jammer : Module_F
    {
        scope = 2;
        scopeCurator = 2;
        curatorCanAttach = 1;
        displayName = "FieldFox RF Jammer (TFAR/ACRE)";
        icon = "\fieldfox\data\icon_fieldfox_ca.paa";
        category = "FF_EW_Category";
        function = "FF_fnc_moduleJammer";
        functionPriority = 1;
        isGlobal = 1;
        isTriggerActivated = 0;
        isDisposable = 0;

        class Attributes : AttributesBase
        {
            class FrequencyMHz : Edit
            {
                property = "FF_Module_EW_Jammer_Freq";
                displayName = "Center Frequency (MHz)";
                tooltip = "Center frequency of the jammer in MHz (default 50 covers typical VHF TFAR/ACRE bands)";
                typeName = "NUMBER";
                defaultValue = "50.0";
            };
            class BandwidthMHz : Edit
            {
                property = "FF_Module_EW_Jammer_BW";
                displayName = "Bandwidth (MHz)";
                tooltip = "Jammed RF bandwidth in MHz (centered on Frequency)";
                typeName = "NUMBER";
                defaultValue = "40.0";
            };
            class PowerDbm : Edit
            {
                property = "FF_Module_EW_Jammer_Power";
                displayName = "TX Power (dBm)";
                tooltip = "Jammer output power in dBm (e.g. 47 = 50 W, 53 = 200 W)";
                typeName = "NUMBER";
                defaultValue = "47";
            };
            class JamRadiusM : Edit
            {
                property = "FF_Module_EW_Jammer_Radius";
                displayName = "Effective Radius (m)";
                tooltip = "Maximum range in meters where TFAR/ACRE radios experience jamming";
                typeName = "NUMBER";
                defaultValue = "1500";
            };
            class JamMode : Combo
            {
                property = "FF_Module_EW_Jammer_Mode";
                displayName = "Jammer Mode";
                tooltip = "Barrage jams full bandwidth continuously; Spot targets narrow band; Sweep scans across bandwidth";
                typeName = "STRING";
                defaultValue = """BARRAGE""";
                class Values
                {
                    class Barrage { name = "Wideband Barrage"; value = "BARRAGE"; };
                    class Spot    { name = "Spot Frequency"; value = "SPOT"; };
                    class Sweep   { name = "Swept Jammer"; value = "SWEEP"; };
                };
            };
            class Active : Checkbox
            {
                property = "FF_Module_EW_Jammer_Active";
                displayName = "Active on Start";
                tooltip = "Enable or disable jamming on mission start";
                typeName = "BOOL";
                defaultValue = "true";
            };
            class ModuleDescription : ModuleDescription {};
        };

        class ModuleDescription : ModuleDescription
        {
            description = "Disrupts TFAR and ACRE2 radio communications within range and matching frequency band, and appears as an active RF signal on the FieldFox. Sync to a vehicle/object in Eden or attach in Zeus to make it mobile.";
        };
    };



    class Man;
    class CAManBase : Man
    {
        class ACE_SelfActions
        {
            class ACE_Equipment
            {
                class FieldFox_OpenAnalyzer
                {
                    displayName = "Open FieldFox Analyzer";
                    condition = "'Item_FieldFox_N9918A' in (items _player)";
                    statement = "[] call FF_fnc_uiHandler;";
                    icon = "\fieldfox\data\icon_fieldfox_ca.paa";
                };
                class FieldFox_ToggleAntenna
                {
                    displayName = "FieldFox: Toggle Omni / Directional Antenna";
                    condition = "'Item_FieldFox_N9918A' in (items _player)";
                    statement = "private _on = !(missionNamespace getVariable ['FF_dirAntennaActive', false]); missionNamespace setVariable ['FF_dirAntennaActive', _on]; hint format ['FieldFox Antenna: %1', ['OMNI (0 dBi)', 'DIRECTIONAL (+9 dBi)'] select _on];";
                    icon = "\fieldfox\data\icon_fieldfox_ca.paa";
                };
                class FieldFox_SwapBattery
                {
                    displayName = "FieldFox: Swap Battery";
                    condition = "('Item_FieldFox_N9918A' in (items _player)) && { 'Item_FieldFox_Battery' in (items _player) }";
                    statement = "[_player] call FF_fnc_swapBattery;";
                    icon = "\fieldfox\data\Item_FieldFox_Battery_ca.paa";
                };
                class FieldFox_CloseDocked
                {
                    displayName = "Close Docked FieldFox";
                    condition = "!isNull (uiNamespace getVariable ['FF_DockedDisplay', displayNull])";
                    statement = "['CLOSE_DOCKED'] call FF_fnc_uiHandler;";
                    icon = "\fieldfox\data\icon_fieldfox_ca.paa";
                };
            };
        };
    };
};

#include "dialogs.hpp"

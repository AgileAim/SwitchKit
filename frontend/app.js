/* SwitchKit — built from frontend-src/main.ts */
"use strict";
(() => {
  // dom.ts
  function $field(id) {
    return document.getElementById(id);
  }
  function $input(id) {
    return document.getElementById(id);
  }
  function $select(id) {
    return document.getElementById(id);
  }
  function $btn(id) {
    return document.getElementById(id);
  }
  function $frame(id) {
    return document.getElementById(id);
  }
  function $val(id, fallback = "") {
    const el = $field(id);
    return el ? el.value : fallback;
  }
  function $setVal(id, value) {
    const el = $field(id);
    if (el) el.value = String(value);
  }
  function $checked(id) {
    const el = $input(id);
    return el ? el.checked : false;
  }
  function $setChecked(id, value) {
    const el = $input(id);
    if (el) el.checked = value;
  }
  function $qsa(selector, root = document) {
    return Array.from(root.querySelectorAll(selector));
  }

  // state.ts
  var state = {
    lang: "zh-CN",
    vendors: [],
    slots: [],
    activePlanFile: null,
    activePlanIsExample: false,
    planObj: null,
    transportKind: "mock",
    lastDiscover: null,
    lastHealthcheck: null,
    lastApply: null,
    lastAiPlan: null,
    lastAiInvestigate: null,
    lastAiDiagnose: null,
    lastAiTranslate: null,
    lastHandoverHtml: "",
    aiSettings: { active_profile: "", profiles: [], presets: [], config_exists: false },
    updateSettings: { source: "auto", custom_mirror_prefix: "" },
    logHighlight: localStorage.getItem("switchkit_v2_log_highlight") !== "0",
    editingProfileId: null,
    importFiles: [],
    importOverrides: {},
    importPreview: null
  };

  // i18n-dict.ts
  var I18N_LANG_KEY = "switchkit_v2_lang";
  var I18N_EN = {
    "SwitchKit v2 \u2014 \u73B0\u573A\u591A\u54C1\u724C\u4EA4\u6362\u673A\u8C03\u8BD5\u5DE5\u4F5C\u53F0": "SwitchKit v2 \u2014 Field Multi-Vendor Switch Debugging Workbench",
    "\u65B9\u6848\u4E0E\u69FD\u4F4D": "Plans & Slots",
    "\u8FDE\u63A5\u4E0E\u6478\u5E95": "Connect & Probe",
    "\u53EA\u8BFB\u4E00\u952E\u4F53\u68C0": "Health Check",
    "\u5B89\u5168\u4E0B\u53D1\u4E0E Diff": "Safe Apply & Diff",
    "AI \u52A9\u624B\u4E0E\u8BBE\u7F6E": "AI & Settings",
    "\u7AE3\u5DE5\u4EA4\u4ED8": "Handover",
    "\u54C1\u724C\u89C4\u5219\u5305": "Vendor Packs",
    "\u9879\u76EE\u69FD\u4F4D": "Project Slots",
    "\u4FBF\u643A\u76EE\u5F55\u52A0\u8F7D\u4E2D...": "Loading portable directory...",
    "\u68C0\u6D4B\u4E2D": "Detecting",
    "\u79BB\u7EBF\u6F14\u793A \xB7 \u534E\u4E3A\u4E24\u9636\u6BB5": "Offline demo \xB7 Huawei two-phase",
    "\u8DDF\u968F\u7CFB\u7EDF": "System",
    "\u62A4\u773C\u6D45\u8272": "Light",
    "\u67D4\u548C\u6DF1\u8272": "Dark",
    "\u5FEB\u6377\u641C\u7D22": "Quick Search",
    "\u4E00\u952E\u4EA4\u4ED8\u62A5\u544A": "Handover Report",
    "\u5237\u65B0": "Refresh",
    "\u5728\u6D4F\u89C8\u5668\u6253\u5F00": "Open in Browser",
    "\u517C\u5BB9\u6A21\u5F0F": "Compatibility Mode",
    "\u5F53\u524D\u73AF\u5883\u672A\u68C0\u6D4B\u5230 WebView2\uFF0C\u5DF2\u81EA\u52A8\u5207\u6362\u4E3A\u7CFB\u7EDF\u6D4F\u89C8\u5668\u6A21\u5F0F\uFF0C\u5168\u90E8\u73B0\u573A\u8C03\u8BD5\u4E0E\u79BB\u7EBF\u529F\u80FD\u5747\u53EF\u6B63\u5E38\u4F7F\u7528\u3002": "WebView2 was not detected in this environment. Switched to system browser mode automatically; all field debugging and offline features are fully available.",
    "\u9879\u76EE\u89C4\u5212\u4E0E\u591A\u69FD\u4F4D\u7BA1\u7406": "Project Planning & Multi-Slot Management",
    "\u9879\u76EE\u65B9\u6848\u4FDD\u5B58\u5728\u672C\u5730": "Project plans are stored in the local",
    "\u76EE\u5F55\uFF0C\u652F\u6301\u62D6\u653E\u5BFC\u5165\u4E0E\u5BFC\u51FA JSON\u3002": "directory; supports drag-and-drop import and JSON export.",
    "+ \u65B0\u5EFA\u69FD\u4F4D": "+ New Slot",
    "\u5BFC\u5165 JSON": "Import JSON",
    "\u5BFC\u51FA\u5F53\u524D JSON": "Export JSON",
    "AI \u8F85\u52A9\u751F\u6210\u65B9\u6848": "AI-Assisted Plan Generation",
    "\u9700\u4EBA\u5DE5\u6838\u5BF9\u540E\u4FDD\u5B58": "Review manually before saving",
    "\u7528\u81EA\u7136\u8BED\u8A00\u63CF\u8FF0\u7F51\u6BB5\u3001\u8BBE\u5907\u4E0E\u70B9\u4F4D\u9700\u6C42\uFF0C\u751F\u6210\u89C4\u5212\u8349\u6848\u540E\u4E00\u952E\u586B\u5165\u7F16\u8F91\u533A": "Describe subnets, devices and site requirements in natural language; generate a draft plan and fill it into the editor with one click",
    "\u9ED8\u8BA4\u8BBE\u5907\u54C1\u724C": "Default Device Vendor",
    "\u57FA\u4E8E\u5F53\u524D\u65B9\u6848\u4FEE\u6539": "Modify Based on Current Plan",
    "\u586B\u5165\u793A\u4F8B\u9700\u6C42": "Fill Sample Request",
    "\u751F\u6210\u89C4\u5212\u8349\u6848": "Generate Draft Plan",
    "\u5C06\u73B0\u573A\u89C4\u5212": "Drag the field plan",
    "\u6587\u4EF6\u76F4\u63A5\u62D6\u653E\u5230\u6B64\u5904\uFF0C\u6216\u4F7F\u7528\u53F3\u4E0A\u89D2\u5BFC\u5165": "file here, or use Import at the top right",
    "\u652F\u6301\u591A\u4E2A\u5F31\u7535\u95F4\u9879\u76EE\u69FD\u4F4D\u72EC\u7ACB\u5E76\u5B58\uFF0C\u70B9\u51FB\u4E0B\u65B9\u5361\u7247\u5373\u53EF\u77AC\u65F6\u5207\u6362": "Multiple weak-current room project slots coexist independently; click a card below to switch instantly",
    "\u672A\u9009\u62E9\u65B9\u6848": "No Plan Selected",
    "\u53EA\u8BFB/\u5F85\u9009": "Read-only / Pending",
    "\u53EF\u89C6\u5316\u586B\u8868": "Visual Form",
    "JSON \u539F\u6587": "JSON Source",
    "8 \u54C1\u724C\u89C4\u5219\u5305\u901F\u89C8": "8 Vendor Packs Overview",
    "\u4FDD\u5B58\u65B9\u6848": "Save Plan",
    "\u5220\u9664\u69FD\u4F4D": "Delete Slot",
    "\u9879\u76EE\u540D\u79F0 (project)": "Project Name (project)",
    "\u7AD9\u70B9/\u5F31\u7535\u95F4 (site)": "Site / Room (site)",
    "\u7BA1\u7406 VLAN (management_vlan)": "Management VLAN (management_vlan)",
    "\u66F4\u65B0\u65E5\u671F (updated)": "Updated (updated)",
    "VLAN \u89C4\u5212\u8868": "VLAN Plan",
    "+ \u6DFB\u52A0 VLAN": "+ Add VLAN",
    "\u540D\u79F0": "Name",
    "\u7F51\u6BB5 (Subnet)": "Subnet",
    "\u7F51\u5173": "Gateway",
    "\u5907\u6CE8": "Notes",
    "\u4EA4\u6362\u673A\u53F0\u8D26\u4E0E\u5FEB\u6377\u751F\u6210": "Switch Inventory & Quick Generate",
    "+ \u6DFB\u52A0\u8BBE\u5907": "+ Add Device",
    "\u4E3B\u673A\u540D": "Hostname",
    "\u89D2\u8272": "Role",
    "\u54C1\u724C\u65B9\u8A00": "Vendor Dialect",
    "\u578B\u53F7": "Model",
    "\u7BA1\u7406 IP": "Management IP",
    "\u52A8\u4F5C": "Actions",
    "\u8BBE\u5907\u8FDE\u63A5\u4E0E\u51B7\u95E8\u673A\u53EA\u8BFB\u81EA\u52A8\u6478\u5E95": "Device Connection & Read-Only Auto Discovery",
    "\u652F\u6301\u4E32\u53E3 Console\u3001SSH \u4E0E\u79BB\u7EBF\u6F14\u793A\u6A21\u5F0F\uFF1B\u8BBE\u5907\u6478\u5E95\u4EC5\u6267\u884C\u53EA\u8BFB\u67E5\u8BE2\u5E76\u81EA\u52A8\u9690\u85CF\u654F\u611F\u4FE1\u606F\u3002": "Supports serial Console, SSH and offline demo mode; discovery only runs read-only queries and hides sensitive information automatically.",
    "\u5207\u6362\u81F3\u79BB\u7EBF\u6F14\u793A": "Offline Demo",
    "\u63A2\u6D4B\u8FDE\u63A5\u4E0E\u63D0\u793A\u7B26": "Probe Connection",
    "\u8BBE\u5907\u8FDE\u63A5\u65B9\u5F0F\uFF08\u540C\u65F6\u7528\u4E8E\u4F53\u68C0\u4E0E\u5B89\u5168\u4E0B\u53D1\uFF09": "Connection Method (used for health check and safe apply)",
    "\u79BB\u7EBF\u6F14\u793A": "Offline Demo",
    "\u79BB\u7EBF\u6F14\u793A\u6A21\u5F0F": "Offline Demo",
    "\u4E32\u53E3 Console (COM)": "Serial (COM)",
    "SSH \u8FDC\u7A0B\u8FDE\u63A5": "SSH Remote",
    "\u5185\u7F6E\u6F14\u793A\u8BBE\u5907\u573A\u666F": "Built-in Demo Scenario",
    "\u534E\u4E3A VRP \u4E24\u9636\u6BB5\u63D0\u4EA4 + \u591A\u9875\u56DE\u663E\u6F14\u793A": "Huawei VRP two-phase commit + multi-page output demo",
    "\u601D\u79D1 IOS \u6F0F\u542F\u7528\u7AEF\u53E3 + \u7B56\u7565\u672A\u751F\u6548\u6F14\u793A": "Cisco IOS missing port activation + policy not effective demo",
    "\u672A\u77E5\u51B7\u95E8\u5DE5\u4E1A\u4EA4\u6362\u673A\u53EA\u8BFB\u6478\u5E95\u6F14\u793A": "Unknown industrial switch read-only discovery demo",
    "\u65E0\u786C\u4EF6\u73B0\u573A\u9884\u6F14 / \u6559\u5B66\u6A21\u5F0F": "Hardware-free Field Rehearsal / Training Mode",
    "\u65E0\u9700\u771F\u5B9E\u8BBE\u5907\u5373\u53EF\u4F53\u9A8C\u81EA\u52A8\u7FFB\u9875\u3001\u8BBE\u5907\u6478\u5E95\u30014 \u9879\u5DE1\u68C0\u3001\u9632\u5931\u8054\u9884\u5BA1\u4E0E\u914D\u7F6E\u751F\u6548\u6838\u9A8C\u3002": "Try auto-paging, discovery, 4 health checks, preflight review and activation verification without real hardware.",
    "\u672C\u673A\u4E32\u53E3 (COM)": "Local Serial Port (COM)",
    "\u6CE2\u7279\u7387 (Baud)": "Baud Rate",
    "9600\uFF08\u4E3B\u6D41\u9ED8\u8BA4\uFF09": "9600 (common default)",
    "38400\uFF08TP-Link JetStream \u5E38\u89C1\uFF09": "38400 (common on TP-Link JetStream)",
    "115200\uFF08\u90E8\u5206\u65B0\u6B3E/\u9AD8\u901F\u53E3\uFF09": "115200 (some newer/high-speed ports)",
    "\u591A\u6CE2\u7279\u7387\u81EA\u52A8\u63A2\u6D4B\u52FE\u9009": "Auto-probe Multiple Baud Rates",
    "\u63A2\u6D4B\u65F6\u4F9D\u6B21\u5C1D\u8BD5 9600/115200/38400/57600": "Try 9600/115200/38400/57600 in order when probing",
    "\u5355\u6B65\u8D85\u65F6 (ms)": "Step Timeout (ms)",
    "\u8BBE\u5907\u7BA1\u7406 IP / \u4E3B\u673A": "Device Management IP / Host",
    "SSH \u7AEF\u53E3": "SSH Port",
    "\u7528\u6237\u540D": "Username",
    "\u5BC6\u7801\uFF08\u4EC5\u7528\u4E8E\u672C\u6B21\u8FDE\u63A5\uFF0C\u4E0D\u4FDD\u5B58\uFF09": "Password (this connection only, not saved)",
    "\u70B9\u51FB\u53F3\u4E0A\u89D2\u300C\u63A2\u6D4B\u8FDE\u63A5\u4E0E\u63D0\u793A\u7B26\u300D\u9A8C\u8BC1\u5F53\u524D\u901A\u9053\u8FDE\u901A\u6027\u4E0E\u8BBE\u5907\u63D0\u793A\u7B26\u3002": 'Click "Probe Connection & Prompt" at the top right to verify connectivity and the device prompt.',
    "\u51B7\u95E8\u673A / \u672A\u77E5\u673A\u578B\u53EA\u8BFB\u81EA\u52A8\u63A2\u547D\u4EE4": "Read-Only Auto-Probe for Uncommon / Unknown Devices",
    "\u4F9D\u6B21\u5C1D\u8BD5": "Tries",
    "\u4E0E\u591A\u54C1\u724C\u53EA\u8BFB\u547D\u4EE4\uFF0C\u81EA\u52A8\u62E6\u622A\u975E\u53EA\u8BFB\u64CD\u4F5C": "and multi-vendor read-only commands in order; blocks non-read-only operations",
    "\u81EA\u52A8\u9690\u85CF\u5BC6\u7801 / IP / SN / MAC": "Auto-hide password / IP / SN / MAC",
    "\u5F00\u59CB\u53EA\u8BFB\u6478\u5E95": "Start Read-Only Discovery",
    "\u9644\u52A0\u53EA\u8BFB\u63A2\u6D4B\u547D\u4EE4\uFF08\u53EF\u9009\uFF0C\u9017\u53F7\u6216\u6362\u884C\u5206\u9694\uFF1B\u4EC5\u5141\u8BB8 display/show/?/help\uFF09": "Extra Read-Only Commands (optional, comma or newline separated; display/show/?/help only)",
    "\u6D4B\u8BD5\u5B89\u5168\u62E6\u622A": "Test Safety Block",
    "\u5C1A\u672A\u6267\u884C\u6478\u5E95\u3002\u53EF\u9009\u62E9\u79BB\u7EBF\u6F14\u793A\u573A\u666F\u6216\u8FDE\u63A5\u4E32\u53E3/SSH \u540E\u70B9\u51FB\u300C\u5F00\u59CB\u53EA\u8BFB\u6478\u5E95\u300D\u3002": 'Discovery has not been run. Choose an offline demo scenario or connect via serial/SSH, then click "Start Read-Only Discovery".',
    "\u8001\u9879\u76EE\u6392\u969C \xB7 \u53EA\u8BFB\u4E00\u952E\u4F53\u68C0": "Legacy Site Troubleshooting \xB7 One-Click Read-Only Health Check",
    "\u8986\u76D6\u7AEF\u53E3\u9519\u5305/err-disable\u3001PoE \u8FC7\u8F7D\u3001MAC/ARP \u8868\u9879\u4E0E STP \u963B\u585E\u73AF\u8DEF\uFF1B\u652F\u6301\u8DE8\u683C\u5F0F MAC/IP \u5FEB\u901F\u5B9A\u4F4D": "Covers port errors/err-disable, PoE overload, MAC/ARP entries and STP blocking loops; supports cross-format MAC/IP lookup",
    "\u5F00\u59CB\u53EA\u8BFB\u4F53\u68C0": "Start Health Check",
    "\u4F53\u68C0\u8303\u56F4\uFF08\u53EF\u591A\u9009\uFF0C\u5168\u4E0D\u52FE\u9009\u9ED8\u8BA4\u8DD1\u5168\u90E8 4 \u9879\uFF09": "Health Check Scope (multi-select; all 4 items run when none selected)",
    "\u7AEF\u53E3\u4E0E\u5149\u8870/\u9519\u5305": "Ports & Optical Power / Errors",
    "PoE \u4F9B\u7535\u9884\u7B97": "PoE Power Budget",
    "MAC / ARP \u8868": "MAC / ARP Table",
    "STP \u751F\u6210\u6811\u72B6\u6001": "STP Status",
    "MAC / IP / \u7AEF\u53E3\u5FEB\u901F\u5B9A\u4F4D\uFF08\u81EA\u52A8\u517C\u5BB9\u5192\u53F7\u3001\u77ED\u6A2A\u7EBF\u7B49 MAC \u683C\u5F0F\uFF09": "Quick MAC / IP / Port Lookup (handles colon, hyphen and other MAC formats)",
    "\u586B\u5165\u793A\u4F8B MAC": "Fill Sample MAC",
    "\u5FEB\u6377\u6392\u67E5\u547D\u4EE4\u7247\u6BB5": "Quick Troubleshooting Snippets",
    "\u534E\u4E3A VRP": "Huawei VRP",
    "\u968F\u5DE6\u4E0A\u89D2\u6240\u9009\u5382\u5546\u81EA\u52A8\u5207\u6362 \xB7 \u652F\u6301\u4E00\u952E\u5E26\u5165\u53EA\u8BFB\u68C0\u67E5\u3001\u590D\u5236\u4E0E\u81EA\u5B9A\u4E49\u4FDD\u5B58": "Switches with the vendor selected above \xB7 insert into read-only check, copy, or save custom snippets",
    "+ \u6DFB\u52A0\u5230\u5F53\u524D\u5382\u5546": "+ Add to Current Vendor",
    "\u7EFC\u5408\u5065\u5EB7\u8BC4\u7EA7": "Overall Health Rating",
    "\u5F85\u4F53\u68C0": "Pending",
    "\u9AD8\u5371\u5F02\u5E38 (Critical)": "Critical",
    "\u63D0\u9192\u5173\u6CE8 (Warning)": "Warning",
    "\u6B63\u5E38\u5206\u9879 (Healthy)": "Healthy",
    "\u70B9\u51FB\u53F3\u4E0A\u89D2\u300C\u6267\u884C\u53EA\u8BFB\u4F53\u68C0\u300D\u83B7\u53D6\u8BBE\u5907 4 \u5927\u9879\u5206\u7EA7\u8BCA\u65AD\u4E0E\u6298\u53E0\u539F\u59CB\u56DE\u663E\u3002": 'Click "Start Health Check" at the top right to get graded diagnostics for 4 categories and collapsible raw output.',
    "AI \u81EA\u52A8\u53EA\u8BFB\u6392\u969C": "AI Read-Only Troubleshooting",
    "\u4EC5\u6267\u884C\u53EA\u8BFB\u67E5\u8BE2\u5E76\u81EA\u52A8\u9690\u85CF\u654F\u611F\u4FE1\u606F\uFF1B\u4EFB\u4F55\u4FEE\u590D\u5EFA\u8BAE\u5747\u9700\u4EBA\u5DE5\u6838\u5BF9\u540E\u518D\u51B3\u5B9A\u662F\u5426\u4E0B\u53D1": "Runs read-only queries only and hides sensitive information automatically; review any remediation suggestion manually before applying",
    "\u586B\u5165\u793A\u4F8B\u6545\u969C": "Fill Sample Fault",
    "\u5F00\u59CB\u53EA\u8BFB\u6392\u969C": "Start Read-Only Troubleshooting",
    "\u6545\u969C\u73B0\u8C61\u63CF\u8FF0": "Symptom Description",
    "\u6700\u5927\u81EA\u52A8\u6392\u67E5\u6B65\u6570": "Max Auto Steps",
    "1 \u6B65": "1 step",
    "2 \u6B65": "2 steps",
    "3 \u6B65\uFF08\u63A8\u8350\uFF09": "3 steps (recommended)",
    "4 \u6B65": "4 steps",
    "5 \u6B65\uFF08\u4E0A\u9650\uFF09": "5 steps (max)",
    "\u8F93\u5165\u6545\u969C\u73B0\u8C61\u540E\u70B9\u51FB\u300C\u5F00\u59CB\u53EA\u8BFB\u6392\u969C\u300D\uFF0C\u5C06\u81EA\u52A8\u5206\u6B65\u67E5\u8BE2\u8BBE\u5907\u72B6\u6001\u3001\u5B9A\u4F4D\u5F02\u5E38\u7AEF\u53E3\u5E76\u7ED9\u51FA\u5E26\u98CE\u9669\u6807\u6CE8\u7684\u5EFA\u8BAE\u547D\u4EE4\u3002": 'Enter a symptom and click "Start Read-Only Troubleshooting"; SwitchKit will query device status step by step, locate abnormal ports and suggest commands with risk labels.',
    "\u5B89\u5168\u4E0B\u53D1 \xB7 \u9632\u5931\u8054\u9884\u5BA1 \xB7 \u751F\u6548\u6838\u9A8C\u4E0E\u914D\u7F6E\u5BF9\u6BD4": "Safe Apply \xB7 Preflight \xB7 Activation Verification & Config Diff",
    "\u4E0B\u53D1\u524D\u81EA\u52A8\u68C0\u67E5\u9AD8\u5371\u65AD\u7F51\u98CE\u9669\uFF0C\u4E0B\u53D1\u4E2D\u76D1\u6D4B\u544A\u8B66\u4E0E\u672A\u63D0\u4EA4\u63D0\u793A\uFF0C\u4E0B\u53D1\u540E\u81EA\u52A8\u6BD4\u5BF9\u6539\u524D\u4E0E\u6539\u540E\u8FD0\u884C\u914D\u7F6E\u3002": "Checks high-risk disconnect risks before apply, watches warnings and uncommitted prompts during apply, and compares before/after running config automatically.",
    "\u5BFC\u51FA\u9879\u76EE\u7AE3\u5DE5\u4EA4\u4ED8\u5305 (ZIP)": "Export Handover Package (ZIP)",
    "\u5F85\u4E0B\u53D1 CLI \u547D\u4EE4\u6E05\u5355": "Pending CLI Command List",
    "\u793A\u4F8B\uFF1A\u534E\u4E3A\u672A\u63D0\u4EA4+\u672A\u751F\u6548\u7B56\u7565": "Sample: Huawei uncommitted + policy not effective",
    "\u793A\u4F8B\uFF1A\u601D\u79D1\u6F0F add \u9632\u5931\u8054\u62E6\u622A": "Sample: Cisco missing add preflight block",
    "\u76EE\u6807\u54C1\u724C\u65B9\u8A00": "Target Vendor Dialect",
    "\u4FDD\u62A4\u7BA1\u7406 VLAN": "Protected Management VLAN",
    "\u81EA\u52A8\u8865\u53D1\u751F\u6548\u547D\u4EE4": "Auto-send Activation Commands",
    "\u81EA\u52A8\u8865\u53D1\u5339\u914D\u7684\u6FC0\u6D3B/\u63D0\u4EA4\u547D\u4EE4": "Auto-send matching activation/commit commands",
    "1. \u9632\u5931\u8054\u9884\u5BA1": "1. Preflight Review",
    "2. \u4EC5\u9884\u6F14\u68C0\u67E5": "2. Dry-Run Check",
    "3. \u4E0B\u53D1\u5E76\u6838\u9A8C\u751F\u6548": "3. Apply & Verify Activation",
    "\u914D\u7F6E\u751F\u6548\u6838\u9A8C\u62A5\u544A": "Configuration Activation Verification Report",
    "\u4E00\u952E\u9001 AI \u8BCA\u65AD\u672A\u751F\u6548\u539F\u56E0": "Send to AI Diagnosis",
    "\u6267\u884C\u9884\u6F14\u6216\u4E0B\u53D1\u540E\uFF0C\u6B64\u5904\u5C55\u793A\u672A\u63D0\u4EA4\u63D0\u793A\u3001\u751F\u6548\u8865\u5168\u5EFA\u8BAE\uFF0C\u4EE5\u53CA\u4E0E\u6700\u65B0\u8FD0\u884C\u914D\u7F6E\u7684\u6838\u9A8C\u5DEE\u5F02\u3002": "After a dry-run or apply, this area shows uncommitted hints, activation suggestions and verification differences against the latest running config.",
    "\u6539\u524D vs \u6539\u540E\u8FD0\u884C\u914D\u7F6E\u9AD8\u4EAE Diff": "Before vs After Running Config Highlighted Diff",
    "\u5C1A\u672A\u5BF9\u6BD4": "Not compared yet",
    "\u9009\u62E9\u5386\u53F2\u6539\u524D\u5FEB\u7167...": "Select a previous before snapshot...",
    "\u9009\u62E9\u5386\u53F2\u6539\u540E\u5FEB\u7167...": "Select a previous after snapshot...",
    "\u5237\u65B0\u5FEB\u7167": "Refresh Snapshots",
    "\u5BF9\u6BD4\u6240\u9009\u5FEB\u7167": "Compare Selected Snapshots",
    "\u4E0B\u53D1\u5B8C\u6210\u540E\u81EA\u52A8\u9AD8\u4EAE\u5C55\u793A\u6539\u524D\u4E0E\u6539\u540E\u914D\u7F6E\u5DEE\u5F02\uFF0C\u4E5F\u53EF\u4ECE\u53F3\u4E0A\u89D2\u9009\u62E9\u5386\u53F2\u5FEB\u7167\u8FDB\u884C\u5BF9\u6BD4\u3002": "After apply, before/after config differences are highlighted automatically; you can also compare historical snapshots from the top right.",
    "\u63A5\u53E3\u914D\u7F6E\u4EC5\u4FDD\u5B58\u5728\u672C\u673A\uFF0C\u4E0D\u4F1A\u4E0A\u4F20\uFF1B\u672A\u914D\u7F6E AI \u65F6\uFF0C\u4E32\u53E3\u8C03\u8BD5\u3001\u4F53\u68C0\u4E0E\u5BFC\u51FA\u7B49\u672C\u5730\u529F\u80FD\u5747\u53EF\u6B63\u5E38\u4F7F\u7528\u3002": "API settings are stored locally and never uploaded; when AI is not configured, serial debugging, health checks, exports and other local features still work.",
    "\u68C0\u67E5\u66F4\u65B0": "Check for Updates",
    "\u5BFC\u51FA\u8131\u654F\u53CD\u9988\u5305 (ZIP)": "Export Sanitized Feedback Package (ZIP)",
    "AI \u6A21\u578B\u4E0E\u63A5\u53E3\u8BBE\u7F6E\uFF08OpenAI \u517C\u5BB9\u63A5\u53E3\uFF09": "AI Model & API Settings (OpenAI-compatible API)",
    "\u8BFB\u53D6\u914D\u7F6E\u72B6\u6001\u4E2D...": "Loading configuration status...",
    "\u5FEB\u6377\u670D\u52A1\u5546\u9884\u8BBE\uFF1A": "Quick Provider Presets:",
    "\u5DF2\u4FDD\u5B58\u6A21\u578B\u69FD\u4F4D": "Saved Model Slots",
    "+ \u65B0\u5EFA\u81EA\u5B9A\u4E49": "+ New Custom",
    "\u7F16\u8F91\u6A21\u578B\u914D\u7F6E": "Edit Model Profile",
    "\u672A\u914D\u7F6E\u5BC6\u94A5": "No API Key Configured",
    "\u914D\u7F6E\u6807\u8BC6 (ID)": "Profile ID",
    "\u663E\u793A\u540D\u79F0": "Display Name",
    "\u670D\u52A1\u5546\u6807\u8BB0 (Provider)": "Provider",
    "\u63A5\u53E3\u5730\u5740 (Base URL\uFF0C\u652F\u6301\u4EFB\u610F\u81EA\u5B9A\u4E49\u7F51\u5173)": "Base URL (any custom gateway supported)",
    "\u6A21\u578B ID (Model\uFF0C\u81EA\u7531\u586B\u5199\u4EFB\u610F\u6A21\u578B\u540D)": "Model ID (any model name)",
    "\u8BF7\u6C42\u8D85\u65F6 (\u79D2\uFF0C3~300)": "Request Timeout (seconds, 3\u2013300)",
    "API Key\uFF08\u4EC5\u4FDD\u5B58\u5728\u672C\u673A\uFF1B\u7559\u7A7A\u4FDD\u5B58\u5C06\u4FDD\u7559\u539F\u5BC6\u94A5\uFF09": "API Key (stored locally only; leave blank to keep the existing key)",
    "\u672C\u5730\u514D\u5BC6\u94A5\u670D\u52A1\uFF08\u5982 Ollama / LM Studio\uFF09": "Local keyless service (e.g. Ollama / LM Studio)",
    "\u6E05\u7A7A\u5DF2\u4FDD\u5B58\u7684 API Key": "Clear saved API Key",
    "\u4FDD\u5B58\u5E76\u8BBE\u4E3A\u5F53\u524D\u6A21\u578B": "Save & Set as Active Model",
    "\u6D4B\u8BD5\u8FDE\u63A5": "Test Connection",
    "\u5220\u9664\u6B64\u914D\u7F6E": "Delete Profile",
    "\u914D\u7F6E\u672A\u751F\u6548 / \u62A5\u9519\u667A\u80FD\u8BCA\u65AD\uFF08\u81EA\u52A8\u9690\u85CF\u654F\u611F\u4FE1\u606F\uFF09": "Smart Diagnosis for Config Not Effective / Errors (auto-hides sensitive info)",
    "\u63D0\u4EA4 AI \u8BCA\u65AD": "Submit AI Diagnosis",
    "\u8BBE\u5907\u54C1\u724C\u65B9\u8A00": "Device Vendor Dialect",
    "\u9644\u52A0": "Extra",
    "\u63A2\u6D4B\u56DE\u663E\uFF08\u53EF\u9009\uFF09": "Probe Output (optional)",
    "AI \u4EC5\u63D0\u4F9B\u6392\u67E5\u5EFA\u8BAE\u4E0E\u53C2\u8003\u547D\u4EE4\uFF0C\u4E0D\u4F1A\u81EA\u52A8\u5411\u8BBE\u5907\u4E0B\u53D1\u4EFB\u4F55\u6539\u52A8\u3002": "AI only provides troubleshooting suggestions and reference commands; it never applies changes to devices automatically.",
    "\u8DE8\u54C1\u724C\u65E7\u914D\u7F6E\u4E00\u952E\u7FFB\u8BD1\u8FC1\u79FB": "Cross-Vendor Config Translation & Migration",
    "\u7FFB\u8BD1\u4E3A\u76EE\u6807\u54C1\u724C CLI": "Translate to Target Vendor CLI",
    "\u6E90\u8BBE\u5907\u54C1\u724C": "Source Vendor",
    "\u76EE\u6807\u8BBE\u5907\u54C1\u724C": "Target Vendor",
    "\u7FFB\u8BD1\u540E\u7684\u76EE\u6807\u54C1\u724C CLI \u8349\u6848\u4E0E\u8FC1\u79FB\u6CE8\u610F\u4E8B\u9879\u5C06\u663E\u793A\u5728\u6B64\u5904\u3002": "The translated target-vendor CLI draft and migration notes will appear here.",
    "\u8F6F\u4EF6\u66F4\u65B0\u6E90\u8BBE\u7F6E": "Software Update Source Settings",
    "\u65AD\u7F51\u673A\u623F\u73AF\u5883\u4E0B\u9759\u9ED8\u8DF3\u8FC7\uFF0C\u4E0D\u5F71\u54CD\u542F\u52A8\u4E0E\u672C\u5730\u8C03\u8BD5\u529F\u80FD": "Skips silently in offline equipment rooms; does not affect startup or local debugging",
    "\u4FDD\u5B58\u66F4\u65B0\u6E90": "Save Update Source",
    "\u7ACB\u5373\u68C0\u67E5\u66F4\u65B0": "Check Now",
    "\u66F4\u65B0\u6E90\u6A21\u5F0F": "Update Source Mode",
    "\u81EA\u52A8\uFF08\u56FD\u5185\u955C\u50CF\u4F18\u5148\uFF0CGitHub \u76F4\u8FDE\u515C\u5E95\uFF09": "Auto (China mirror first, GitHub direct fallback)",
    "GitHub \u76F4\u8FDE": "GitHub direct",
    "\u81EA\u5B9A\u4E49\u52A0\u901F\u524D\u7F00": "Custom Mirror Prefix",
    "\u81EA\u5B9A\u4E49\u52A0\u901F\u524D\u7F00\uFF08\u9009\u586B\uFF0C\u4EC5\u4FDD\u5B58\u5728\u672C\u673A\uFF09": "Custom Mirror Prefix (optional, stored locally only)",
    "\u5F53\u524D\u7B56\u7565\uFF1A\u81EA\u52A8\uFF08\u56FD\u5185\u955C\u50CF\u4F18\u5148\u515C\u5E95\uFF09": "Current policy: Auto (China mirror first with fallback)",
    "\u53CD\u9988\u51B7\u95E8\u673A\u578B \xB7 \u5BFC\u51FA\u8131\u654F\u8BCA\u65AD\u5305 (ZIP)": "Report Uncommon Device \xB7 Export Sanitized Diagnostic Package (ZIP)",
    "\u5BFC\u51FA\u524D\u81EA\u52A8\u9690\u85CF\u5BC6\u7801\u3001\u5BC6\u94A5\u3001\u56E2\u4F53\u5B57\u3001\u7BA1\u7406 IP\u3001\u5E8F\u5217\u53F7\u4E0E MAC \u5730\u5740": "Automatically hides passwords, keys, community strings, management IPs, serial numbers and MAC addresses before export",
    "\u751F\u6210\u5E76\u4E0B\u8F7D\u8131\u654F\u8BCA\u65AD\u5305": "Generate & Download Sanitized Package",
    "\u51B7\u95E8\u673A\u54C1\u724C\u7EBF\u7D22": "Uncommon Device Vendor Hint",
    "\u8BBE\u5907\u578B\u53F7\u7EBF\u7D22": "Device Model Hint",
    "\u73B0\u8C61\u8BF4\u660E": "Symptom Notes",
    "\u9879\u76EE\u7AE3\u5DE5\u9A8C\u6536\u4E0E\u7532\u65B9\u4EA4\u4ED8\u4E2D\u5FC3": "Project Acceptance & Client Handover Center",
    "\u586B\u5199\u9879\u76EE\u4E0E\u53CC\u65B9\u9A8C\u6536\u4FE1\u606F\uFF0C\u4E00\u952E\u5728\u7EBF\u9884\u89C8\u6253\u5370 A4 \u7AE3\u5DE5\u9A8C\u6536\u5355\u6216\u5BFC\u51FA\u5B8C\u6574\u5F52\u6863\u538B\u7F29\u5305\u3002": "Fill in project and acceptance details to preview/print the A4 acceptance report online or export the complete archive package.",
    "\u76F4\u63A5\u6253\u5370 / \u53E6\u5B58\u4E3A PDF": "Print / Save as PDF",
    "\u5F39\u7A97\u653E\u5927\u9884\u89C8": "Enlarge Preview",
    "\u4EA4\u4ED8\u62A5\u544A\u4FE1\u606F": "Handover Report Details",
    "\u79BB\u7EBF\u53EF\u751F\u6210": "Offline Ready",
    "\u89C4\u5212\u65B9\u6848\uFF1A\u5F85\u52A0\u8F7D": "Plan: Pending",
    "\u4F53\u68C0\u6458\u8981\uFF1A\u672A\u91C7\u96C6": "Health: Pending",
    "\u914D\u7F6E\u5BF9\u6BD4\uFF1A\u672A\u91C7\u96C6": "Diff: Pending",
    "\u5173\u8054\u9879\u76EE\u65B9\u6848": "Linked Project Plan",
    "\u9879\u76EE\u540D\u79F0": "Project Name",
    "\u9A8C\u6536\u65E5\u671F": "Acceptance Date",
    "\u7532\u65B9\u5355\u4F4D": "Client Organization",
    "\u65BD\u5DE5\u5355\u4F4D": "Contractor",
    "\u62A5\u544A\u62AC\u5934 / \u4EA4\u4ED8\u5355\u4F4D\uFF08\u9009\u586B\uFF1B\u7559\u7A7A\u5219\u4F7F\u7528\u901A\u7528\u6807\u9898\u4E0E\u9879\u76EE\u540D\u4F5C\u4E3A\u6587\u4EF6\u540D\u524D\u7F00\uFF09": "Report Header / Delivery Unit (optional; leave blank to use the generic title and project name as filename prefix)",
    "\u73B0\u573A\u5DE5\u7A0B\u5E08": "Field Engineer",
    "\u5907\u6CE8\u8BF4\u660E": "Notes",
    "\u62A5\u544A\u4E0E\u538B\u7F29\u5305\u5305\u542B\u5185\u5BB9": "Report & Package Contents",
    "\u9879\u76EE\u89C4\u5212\u4E0E VLAN \u8868": "Project Plan & VLAN Table",
    "\u8BBE\u5907\u53F0\u8D26": "Device Inventory",
    "\u6700\u8FD1\u4E00\u6B21\u53EA\u8BFB\u4F53\u68C0\u6458\u8981": "Latest Read-Only Health Check Summary",
    "\u6539\u524D\u6539\u540E\u914D\u7F6E Diff": "Before/After Config Diff",
    "\u539F\u59CB\u914D\u7F6E\u5907\u4EFD": "Raw Configuration Backups",
    "\u663E\u793A\u9875\u811A\u5DE5\u5177\u6807\u8BC6\uFF08\u53D6\u6D88\u52FE\u9009\u540E\u5B8C\u5168\u65E0\u6C34\u5370\u5BFC\u51FA\uFF09": "Show footer tool mark (uncheck for a completely watermark-free export)",
    "\u5728\u7EBF\u9884\u89C8 A4 \u9A8C\u6536\u62A5\u544A": "Preview A4 Acceptance Report",
    "\u4E00\u952E\u5BFC\u51FA\u7532\u65B9\u4EA4\u4ED8\u5305 (ZIP)": "Export Client Handover Package (ZIP)",
    "A4 \u9A8C\u6536\u62A5\u544A\u5728\u7EBF\u9884\u89C8": "A4 Acceptance Report Online Preview",
    "\u70B9\u51FB\u5DE6\u4FA7\u6309\u94AE\u6216\u4FEE\u6539\u4FE1\u606F\u540E\u5237\u65B0\u9884\u89C8": "Click the button on the left or edit details to refresh the preview",
    "A4 \u7AE3\u5DE5\u9A8C\u6536\u5355\u9884\u89C8": "A4 Acceptance Report Preview",
    "\u5173\u95ED": "Close",
    "\u9009\u62E9": "Select",
    "\u6267\u884C / \u590D\u5236\u547D\u4EE4": "Execute / Copy command",
    "A4 \u7AE3\u5DE5\u9A8C\u6536\u5355\u5168\u5C4F\u9884\u89C8": "A4 Acceptance Report Fullscreen Preview",
    "A4 \u7AE3\u5DE5\u9A8C\u6536\u5355\u5168\u5C4F\u9884\u89C8\u753B\u5E03": "A4 Acceptance Report Fullscreen Preview Canvas",
    "\u5168\u5C40\u5FEB\u6377\u547D\u4EE4\u9762\u677F": "Global Command Palette",
    "\u8F93\u5165\u5173\u952E\u5B57\u641C\u7D22\uFF1A\u89C6\u56FE\u5207\u6362\u3001\u4E3B\u9898\u3001\u5FEB\u6377\u7247\u6BB5\u6216 8 \u5927\u5382\u5546\u5E38\u7528\u547D\u4EE4...": "Type keywords: views, themes, snippets or common commands for 8 vendors...",
    "\u4E3B\u5DE5\u4F5C\u533A\u5BFC\u822A": "Main workspace navigation",
    "\u65B9\u6848\u4E0E\u9879\u76EE\u69FD\u4F4D (Alt+1)": "Plans & project slots (Alt+1)",
    "\u8BBE\u5907\u8FDE\u63A5\u4E0E\u51B7\u95E8\u673A\u53EA\u8BFB\u6478\u5E95 (Alt+2)": "Device connection & read-only discovery (Alt+2)",
    "\u53EA\u8BFB\u4E00\u952E\u4F53\u68C0\u4E0E MAC/IP \u5B9A\u4F4D (Alt+3)": "Read-only health check & MAC/IP lookup (Alt+3)",
    "\u9632\u5931\u8054\u9884\u5BA1\u3001\u5B89\u5168\u4E0B\u53D1\u4E0E\u914D\u7F6E\u5BF9\u6BD4 (Alt+4)": "Preflight, safe apply & config diff (Alt+4)",
    "AI \u52A9\u624B\u4E0E\u8BBE\u7F6E (Alt+5)": "AI assistant & settings (Alt+5)",
    "\u7532\u65B9\u7AE3\u5DE5\u9A8C\u6536\u62A5\u544A\u4E0E\u4EA4\u4ED8\u5305 (Alt+6)": "Client acceptance report & handover package (Alt+6)",
    "\u4FBF\u643A\u6570\u636E\u6839\u76EE\u5F55": "Portable data root",
    "\u70B9\u51FB\u5207\u6362\u8FDE\u63A5\u65B9\u5F0F\u6216\u79BB\u7EBF\u6F14\u793A\u6A21\u5F0F": "Click to switch connection method or offline demo mode",
    "\u754C\u9762\u4E3B\u9898\u5207\u6362": "UI theme switcher",
    "\u81EA\u52A8\u8DDF\u968F Windows \u7CFB\u7EDF\u6D45\u8272/\u6DF1\u8272\u8BBE\u7F6E": "Follow Windows light/dark system setting",
    "\u6696\u7C73\u767D\u62A4\u773C\u6D45\u8272\u4E3B\u9898": "Warm off-white eye-friendly light theme",
    "\u4F4E\u7729\u5149\u67D4\u548C\u6DF1\u8272\u4E3B\u9898": "Low-glare soft dark theme",
    "\u6253\u5F00\u5168\u5C40\u5FEB\u6377\u547D\u4EE4\u9762\u677F (Ctrl+K)": "Open global command palette (Ctrl+K)",
    "\u4E00\u952E\u6253\u5F00\u7532\u65B9\u4EA4\u4ED8\u62A5\u544A\u9884\u89C8\u4E0E\u5BFC\u51FA\u4E2D\u5FC3 (Alt+6)": "Open the client handover preview & export center (Alt+6)",
    "\u5237\u65B0\u672C\u5730\u72B6\u6001\u4E0E\u65B9\u6848\u6570\u636E": "Refresh local status and plan data",
    "\u5728\u7CFB\u7EDF\u9ED8\u8BA4\u6D4F\u89C8\u5668\u4E2D\u6253\u5F00\u5F53\u524D\u9875\u9762": "Open this page in the system default browser",
    "\u65B0\u5EFA\u6587\u4EF6\u540D\uFF0C\u5982 b2_cctv.json": "New filename, e.g. b2_cctv.json",
    "\u4F8B\u5982\uFF1A\u5E2E\u6211\u89C4\u5212 B \u680B 3 \u5C42\u5F31\u7535\u95F4\uFF1A\u529E\u516C\u7F51 VLAN 10\uFF08192.168.10.0/24\uFF09\uFF0C\u76D1\u63A7\u7F51 VLAN 20\uFF08192.168.20.0/24\uFF09\uFF0C\u7BA1\u7406 VLAN 99\uFF1B1 \u53F0\u534E\u4E3A\u6838\u5FC3\u4EA4\u6362\u673A\u548C 2 \u53F0\u63A5\u5165\u4EA4\u6362\u673A\uFF0C\u4E0A\u8054\u505A Trunk \u653E\u884C\u5168\u90E8\u4E1A\u52A1\u548C\u7BA1\u7406 VLAN...": "e.g. Plan the 3F weak-current room of Building B: Office VLAN 10 (192.168.10.0/24), CCTV VLAN 20 (192.168.20.0/24), Management VLAN 99; one Huawei core switch and two access switches, uplink Trunk allowing all service and management VLANs...",
    "\u5982\uFF1AA\u680B\u529E\u516C\u4E0E\u5B89\u9632\u7F51": "e.g. Building A Office & Security Network",
    "\u5982\uFF1A3F \u5F31\u7535\u95F4": "e.g. 3F Weak-Current Room",
    "\u5728\u6B64\u7F16\u8F91\u6216\u7C98\u8D34\u9879\u76EE\u89C4\u5212 JSON...": "Edit or paste project plan JSON here...",
    "\u73B0\u573A\u8F93\u5165\u4F1A\u8BDD\u5BC6\u7801": "Enter session password on site",
    "\u4F8B\u5982\uFF1Ashow version, display device": "e.g. show version, display device",
    "\u6D4B\u8BD5\u5B89\u5168\u62E6\u622A\uFF08\u6A21\u62DF\u53D1\u9001\u5199\u547D\u4EE4\uFF09": "Test safety block (simulate a write command)",
    "\u8F93\u5165\u7EC8\u7AEF MAC\u3001IP \u6216\u63A5\u53E3\u540D\u8FC7\u6EE4\u5B9A\u4F4D...": "Enter terminal MAC, IP or interface to filter...",
    "\u81EA\u5B9A\u4E49\u7247\u6BB5\u540D\u79F0\uFF08\u5982\uFF1A\u67E5\u7535\u6E90\u72B6\u6001\uFF09": "Custom snippet name (e.g. Check power status)",
    "\u53EA\u8BFB\u547D\u4EE4\uFF08\u5982\uFF1Adisplay power\uFF09": "Read-only command (e.g. display power)",
    "\u5982\uFF1A3 \u697C\u76D1\u63A7\u753B\u9762\u5361\u987F\u3001\u90E8\u5206\u6444\u50CF\u5934\u65F6\u901A\u65F6\u65AD\uFF0C\u6000\u7591\u7AEF\u53E3\u9519\u5305\u6216 PoE \u4F9B\u7535\u544A\u8B66": "e.g. 3F CCTV video stutters and some cameras flap; suspect port errors or PoE power alarms",
    "\u6BCF\u884C\u4E00\u6761 CLI \u547D\u4EE4\uFF0C\u4F8B\u5982\uFF1A\nsystem-view\nvlan 200\nquit": "One CLI command per line, e.g.:\nsystem-view\nvlan 200\nquit",
    "\u5982 zhipu \u6216 my-gateway": "e.g. zhipu or my-gateway",
    "\u5982 \u667A\u8C31 GLM / \u516C\u53F8\u5185\u7F51\u7F51\u5173": "e.g. Zhipu GLM / Corporate Gateway",
    "\u5982 glm-4.5-flash / deepseek-chat / qwen2.5:7b": "e.g. glm-4.5-flash / deepseek-chat / qwen2.5:7b",
    "\u8BF7\u8F93\u5165\u60A8\u7684 API Key\uFF08\u672C\u5730\u6A21\u578B\u53EF\u7559\u7A7A\uFF09": "Enter your API Key (optional for local models)",
    "\u53EF\u9009\u586B\u5165\u8BBE\u5907 ? \u5E2E\u52A9\u8F93\u51FA\u8F85\u52A9\u5B9A\u4F4D\u8BED\u6CD5": "Optionally paste device ? help output to assist syntax diagnosis",
    "\u7C98\u8D34\u6216\u4ECE\u300C\u5B89\u5168\u4E0B\u53D1\u300D\u5E26\u5165\u8BBE\u5907\u56DE\u663E\uFF08\u53D1\u9001\u524D\u81EA\u52A8\u9690\u85CF\u5BC6\u7801\u3001IP\u3001SN \u4E0E MAC\uFF09...": 'Paste or carry device output from "Safe Apply" (passwords, IPs, SNs and MACs are hidden before sending)...',
    "\u7C98\u8D34\u65E7\u4EA4\u6362\u673A\u914D\u7F6E\u7247\u6BB5\uFF08\u5982\u601D\u79D1 VLAN / Trunk / SVI \u914D\u7F6E\uFF0C\u654F\u611F\u5BC6\u7801\u4F1A\u81EA\u52A8\u9690\u85CF\uFF09...": "Paste legacy switch config snippets (e.g. Cisco VLAN / Trunk / SVI; sensitive passwords are hidden automatically)...",
    "\u4F8B\u5982\uFF1Ahttps://gh-proxy.com/": "e.g. https://gh-proxy.com/",
    "\u5982\uFF1A\u8FC8\u666E / \u8FEA\u666E / \u67D0\u5DE5\u4E1A\u5BFC\u8F68\u4EA4\u6362\u673A": "e.g. Maipu / DPtech / an industrial DIN-rail switch",
    "\u5982\uFF1AMP-S4320-28P": "e.g. MP-S4320-28P",
    "\u5982\uFF1A\u67D0\u5B50\u89C6\u56FE\u9700\u989D\u5916\u6267\u884C confirm \u624D\u751F\u6548": "e.g. a sub-view needs an extra confirm to take effect",
    "\u81EA\u52A8\u5E26\u5165\u5F53\u524D\u9879\u76EE\u65B9\u6848\u540D\u79F0": "Auto-filled from the current project plan name",
    "\u5982\uFF1A\u67D0\u67D0\u56ED\u533A\u7269\u4E1A\u7BA1\u7406\u6709\u9650\u516C\u53F8": "e.g. XX Park Property Management Co., Ltd.",
    "\u5982\uFF1A\u67D0\u67D0\u7F51\u7EDC\u96C6\u6210\u5DE5\u7A0B\u516C\u53F8": "e.g. XX Network Integration Engineering Co.",
    "\u5982\uFF1A\u534E\u4E1C\u5F31\u7535\u96C6\u6210\u5DE5\u7A0B\u90E8\uFF08\u53EF\u9009\uFF09": "e.g. East China Integration Dept. (optional)",
    "\u586B\u5199\u5B9E\u65BD\u8D1F\u8D23\u4EBA\u59D3\u540D": "Enter the implementation lead's name",
    "\u53EF\u586B\u5199\u73B0\u573A\u8D34\u6807\u8BF4\u660E\u3001\u5272\u63A5\u65F6\u95F4\u3001\u9057\u7559\u8DDF\u8FDB\u9879\u7B49...": "Labeling notes, cutover time, follow-up items, etc...",
    "(\u65E0\u63D0\u793A\u7B26)": "(no prompt)",
    "(\u65E0\u8F93\u51FA)": "(no output)",
    "3 \u697C\u76D1\u63A7\u753B\u9762\u5361\u987F\u3001\u90E8\u5206\u6444\u50CF\u5934\u65F6\u901A\u65F6\u65AD\uFF0C\u8BF7\u6392\u67E5\u7AEF\u53E3\u9519\u5305\u3001PoE \u4F9B\u7535\u4E0E\u751F\u6210\u6811\u963B\u585E\u60C5\u51B5\u3002": "3F CCTV video stutters and some cameras flap; check port errors, PoE power and STP blocking.",
    "\u65E0\u6B65\u9AA4\u8F93\u51FA": "No step output",
    "AI \u89C4\u5212\u8349\u6848\uFF08\u672A\u4FDD\u5B58\uFF09": "AI Plan Draft (unsaved)",
    "AI \u8BCA\u65AD\u8BF7\u6C42\u5931\u8D25": "AI diagnosis request failed",
    "Alt+1 \xB7 \u9879\u76EE\u89C4\u5212\u4E0E\u591A\u69FD\u4F4D\u7BA1\u7406": "Alt+1 \xB7 Project planning & multi-slot management",
    "Alt+2 \xB7 \u4E32\u53E3 Console / SSH / \u53EA\u8BFB\u6478\u5E95": "Alt+2 \xB7 Serial Console / SSH / read-only discovery",
    "Alt+3 \xB7 4 \u5927\u9879\u4F53\u68C0\u4E0E\u5FEB\u6377\u547D\u4EE4\u7247\u6BB5": "Alt+3 \xB7 4-category health check & quick snippets",
    "Alt+4 \xB7 \u9632\u5931\u8054\u9884\u5BA1\u3001\u4E0B\u53D1\u6838\u9A8C\u4E0E\u5BF9\u6BD4": "Alt+4 \xB7 Preflight, apply verification & diff",
    "Alt+5 \xB7 \u6A21\u578B\u8BBE\u7F6E\u3001\u8BCA\u65AD\u7FFB\u8BD1\u4E0E\u66F4\u65B0\u6E90": "Alt+5 \xB7 Model settings, diagnosis/translation & update source",
    "Alt+6 \xB7 A4 \u9A8C\u6536\u62A5\u544A\u9884\u89C8\u4E0E\u4EA4\u4ED8\u5305": "Alt+6 \xB7 A4 acceptance report preview & handover package",
    "Cisco IOS/IOS-XE \u591A\u6570\u547D\u4EE4\u5373\u65F6\u751F\u6548\uFF0C\u4F46\u90E8\u5206 VLAN \u6570\u636E\u5E93/\u5B50\u89C6\u56FE\u5728 exit \u9000\u51FA\u540E\u624D\u843D\u76D8\u81F3 running-config\uFF1B\u63A5\u53E3\u9ED8\u8BA4\u53EF\u80FD shutdown\uFF0C\u7ED3\u675F\u9700 write memory\u3002": "Most Cisco IOS/IOS-XE commands take effect immediately, but some VLAN database/sub-view changes are written to running-config only after exiting; interfaces may default to shutdown, and write memory is required at the end.",
    "Cisco \u90E8\u5206\u7248\u672C VLAN \u521B\u5EFA/\u6539\u540D\u5728\u9000\u51FA config-vlan \u89C6\u56FE\u540E\u624D\u63D0\u4EA4\u751F\u6548": "On some Cisco versions, VLAN create/rename is committed only after exiting the config-vlan view",
    "Comware V7 \u652F\u6301 save force\uFF1B\u65E7\u7248 V5 \u53EF\u80FD\u9700\u8981 save \u540E\u54CD\u5E94 y\u3002": "Comware V7 supports save force; older V5 may require save followed by y.",
    "H3C Comware \u901A\u5E38\u5373\u65F6\u751F\u6548\uFF0C\u90E8\u5206\u5B89\u5168/ACL/QoS/\u805A\u5408\u6216\u89C6\u56FE\u914D\u7F6E\u9700\u5728\u9000\u51FA\u89C6\u56FE\u6216\u6267\u884C\u786E\u8BA4\u52A8\u4F5C\u540E\u624D\u5E94\u7528\uFF0C\u7ED3\u675F\u540E\u6267\u884C save force \u4FDD\u5B58\u3002": "H3C Comware commands usually take effect immediately, but some security/ACL/QoS/aggregation or view configurations apply only after exiting the view or confirming; run save force at the end.",
    "JSON \u89E3\u6790\u63D0\u793A\uFF1A": "JSON parse notice: ",
    "RGOS \u547D\u4EE4\u4E0E Cisco IOS \u9AD8\u5EA6\u76F8\u4F3C\uFF0C\u90E8\u5206\u7248\u672C\u4F7F\u7528 show mac-address-table\u3002": "RGOS commands are very similar to Cisco IOS; some versions use show mac-address-table.",
    "TP-Link JetStream \u9ED8\u8BA4\u4E32\u53E3\u6CE2\u7279\u7387\u591A\u4E3A 38400\uFF0CCLI \u4E3A\u7C7B Cisco \u98CE\u683C\uFF1B\u591A\u6570\u547D\u4EE4\u5373\u65F6\u751F\u6548\uFF0C\u9700\u8FDB\u5165\u914D\u7F6E\u89C6\u56FE\uFF08configure\uFF09\u4E0B\u53D1\u5E76\u6267\u884C copy running-config startup-config \u4FDD\u5B58\u3002": "TP-Link JetStream serial baud defaults to 38400 and its CLI is Cisco-like; most commands take effect immediately, but you must enter configure mode to apply them and run copy running-config startup-config to save.",
    "TP-Link JetStream \u9ED8\u8BA4\u6CE2\u7279\u7387\u5E38\u89C1\u4E3A 38400\uFF0C\u82E5\u63A2\u6D4B\u65E0\u54CD\u5E94\u8BF7\u5C1D\u8BD5 9600 / 115200\u3002": "TP-Link JetStream commonly defaults to 38400 baud; if probing gets no response, try 9600 / 115200.",
    "Trunk \u589E\u8865 VLAN \u52A1\u5FC5\u4F7F\u7528 switchport trunk allowed vlan add <vlan-id>\uFF0C\u7981\u6B62\u76F4\u63A5\u8986\u76D6\u3002": "When adding VLANs to a Trunk, always use switchport trunk allowed vlan add <vlan-id>; never overwrite the list.",
    "Trunk \u589E\u8865 VLAN \u8BF7\u4F7F\u7528 switchport trunk allowed vlan add <vlan-id>\uFF0C\u907F\u514D\u8986\u76D6\u539F\u7BA1\u7406 VLAN\u3002": "Use switchport trunk allowed vlan add <vlan-id> when adding Trunk VLANs to avoid overwriting the management VLAN.",
    "Trunk \u653E\u884C\u65B0 VLAN \u65F6\u52A1\u5FC5\u4F7F\u7528 port trunk allow-pass vlan\uFF0C\u5207\u52FF\u8BEF\u8986\u5199\u539F\u7BA1\u7406 VLAN\u3002": "Use port trunk allow-pass vlan when allowing new VLANs on a Trunk; never overwrite the existing management VLAN.",
    "VLAN \u521B\u5EFA/\u6539\u540D\u5EFA\u8BAE\u9000\u51FA config-vlan \u89C6\u56FE\u540E\u518D\u6838\u9A8C": "After creating/renaming a VLAN, exit the config-vlan view before verifying",
    "VLAN \u914D\u7F6E\u5EFA\u8BAE\u9000\u51FA\u89C6\u56FE\u540E\u6838\u9A8C\u8FD0\u884C\u914D\u7F6E": "After VLAN configuration, exit the view and verify the running config",
    "VRP \u533A\u5206\u4F20\u7EDF\u5373\u65F6\u751F\u6548\uFF08S \u7CFB\u5217 VRPv5\uFF09\u4E0E\u4E24\u9636\u6BB5\u63D0\u4EA4\uFF08CloudEngine / \u90E8\u5206 VRPv8\uFF09\uFF0C\u8BF7\u4EE5\u63D0\u793A\u7B26\u4E0E\u5B9E\u9645\u56DE\u663E\u4E3A\u51C6\u3002": "VRP distinguishes legacy immediate mode (S-series VRPv5) from two-phase commit (CloudEngine / some VRPv8); rely on the prompt and actual output.",
    "ZXR10 \u4E0D\u540C\u8F6F\u4EF6\u7248\u672C\u7684 VLAN / MAC \u8868\u547D\u4EE4\u53EF\u80FD\u7565\u6709\u5DEE\u5F02\uFF0C\u53EF\u5148\u7528 ? \u53EA\u8BFB\u63A2\u6D4B\u786E\u8BA4\u3002": "VLAN / MAC table commands differ slightly across ZXR10 software versions; confirm with read-only ? probing first.",
    "[\u672A\u751F\u6548\u544A\u8B66]": "[Not effective]",
    "\xB7 \u5DF2\u9690\u85CF\u654F\u611F\u4FE1\u606F": " \xB7 sensitive info hidden",
    "\xB7 \u5F53\u524D\u6FC0\u6D3B": " \xB7 Active",
    "\u4E00\u952E\u586B\u5165\u5F53\u524D\u65B9\u6848": "Fill Current Plan",
    "\u4E00\u952E\u5E26\u5165\u4E0B\u53D1\u533A\uFF08\u81EA\u52A8\u9884\u5BA1\uFF09": "Send to Apply (auto preflight)",
    "\u4E09\u5C42\u53E3\u6216\u65B0\u542F\u63A5\u53E3\u5B8C\u6210\u540E\u901A\u5E38\u9700\u6267\u884C no shutdown": "Layer-3 or newly enabled interfaces usually require no shutdown",
    "\u4E0B\u53D1\u540E\u5EFA\u8BAE\u6BD4\u5BF9 display current-configuration \u4E0E\u9884\u671F\u5173\u952E\u9879\u3002": "After apply, compare display current-configuration against the expected key items.",
    "\u4E0B\u53D1\u540E\u81EA\u52A8\u6BD4\u5BF9 show running-config\uFF0C\u786E\u4FDD VLAN \u4E0E\u63A5\u53E3\u72B6\u6001\u5747\u7B26\u5408\u9884\u671F\u3002": "After apply, automatically compare show running-config to confirm VLAN and interface states.",
    "\u4E0B\u53D1\u540E\u81EA\u52A8\u6BD4\u5BF9 show running-config\uFF0C\u786E\u4FDD\u914D\u7F6E\u9879\u771F\u5B9E\u751F\u6548\u3002": "After apply, automatically compare show running-config to confirm the configuration is effective.",
    "\u4E0B\u53D1\u6267\u884C\u5931\u8D25": "Apply failed",
    "\u4E0B\u8F7D ZIP": "Download ZIP",
    "\u4E0B\u8F7D\u8131\u654F ZIP": "Download Sanitized ZIP",
    "\u4E0D\u5F71\u54CD\u590D\u5236\u4E0E\u5BFC\u51FA\u539F\u59CB\u7EAF\u6587\u672C": "Copying and exporting the original plain text is unaffected",
    "\u4E24\u9636\u6BB5\u63D0\u4EA4": "Two-phase commit",
    "\u4E2D\u5174 ZTE-ROS / ZXR10": "ZTE-ROS / ZXR10",
    "\u4E2D\u5174 ZTE-ROS\uFF08ZXR10 \u7CFB\u5217\uFF09\u91C7\u7528\u7C7B Cisco CLI\uFF0C\u591A\u6570\u547D\u4EE4\u5373\u65F6\u751F\u6548\uFF1B\u63A5\u53E3\u9ED8\u8BA4\u53EF\u80FD\u5904\u4E8E shutdown\uFF0C\u914D\u7F6E\u5B8C\u6210\u540E\u9700\u6267\u884C write \u4FDD\u5B58\u3002": "ZTE ZTE-ROS (ZXR10 series) uses a Cisco-like CLI; most commands take effect immediately, interfaces may default to shutdown, and write is required to save.",
    "\u4E3B\u673A\u540D / \u63D0\u793A\u7B26": "Hostname / Prompt",
    "\u4E3B\u9898": "Theme",
    "\u4E3B\u9898\uFF1A\u62A4\u773C\u6D45\u8272": "Theme: Light",
    "\u4E3B\u9898\uFF1A\u67D4\u548C\u6DF1\u8272": "Theme: Dark",
    "\u4E3B\u9898\uFF1A\u8DDF\u968F\u7CFB\u7EDF": "Theme: System",
    "\u4F4E\u7729\u5149\u6DF1\u8272\u4E3B\u9898": "Low-glare dark theme",
    "\u4F53\u68C0\u5931\u8D25": "Health check failed",
    "\u4F53\u68C0\u6458\u8981\uFF1A\u5DF2\u5C31\u7EEA": "Health: Ready",
    "\u4FDD\u5B58 AI \u914D\u7F6E\u5931\u8D25": "Failed to save AI configuration",
    "\u4FDD\u5B58\u547D\u4EE4\u4E3A copy running-config startup-config\uFF0C\u90E8\u5206\u578B\u53F7\u4F1A\u8BE2\u95EE\u786E\u8BA4\u3002": "The save command is copy running-config startup-config; some models ask for confirmation.",
    "\u4FDD\u5B58\u5F53\u524D\u8FD0\u884C\u914D\u7F6E\u81F3\u542F\u52A8\u6587\u4EF6\uFF08\u5F3A\u5236\u65E0\u4EA4\u4E92\u786E\u8BA4\uFF09": "Save the running config to the startup file (forced, no interactive prompt)",
    "\u4FDD\u5B58\u65B9\u6848\u5931\u8D25": "Failed to save plan",
    "\u4FDD\u5B58\u66F4\u65B0\u6E90\u8BBE\u7F6E\u5931\u8D25": "Failed to save update source settings",
    "\u5065\u5EB7\u6B63\u5E38": "Healthy",
    "\u514D\u5BC6\u94A5": "Keyless",
    "\u5168\u7A0B\u53EA\u8BFB\u5B89\u5168": "Fully read-only and safe",
    "\u5168\u90E8\u9884\u671F\u914D\u7F6E\u5DF2\u786E\u8BA4\u751F\u6548": "All expected configuration confirmed effective",
    "\u5173\u952E\u5B57": "Keyword",
    "\u51B7\u95E8\u5DE5\u4E1A\u673A": "Uncommon industrial switch",
    "\u51B7\u95E8\u673A\u578B\u8BF7\u5148\u4F7F\u7528\u53EA\u8BFB\u63A2\u6D4B\uFF08? / help / show version\uFF09\u4E0E\u8131\u654F\u53CD\u9988\u5305\u6536\u96C6\u89C4\u5219\uFF0C\u518D\u5728 vendors/ \u4E0B\u65B0\u589E\u6216\u8C03\u6574 JSON \u65B9\u8A00\u3002": "For uncommon devices, use read-only probing (? / help / show version) and the sanitized feedback package to collect rules, then add or adjust a JSON dialect under vendors/.",
    "\u5207\u6362\u5230\uFF1AAI \u52A9\u624B\u4E0E\u8BBE\u7F6E": "Switch to: AI Assistant & Settings",
    "\u5207\u6362\u5230\uFF1A\u53EA\u8BFB\u4E00\u952E\u4F53\u68C0": "Switch to: Read-Only Health Check",
    "\u5207\u6362\u5230\uFF1A\u5B89\u5168\u4E0B\u53D1\u4E0E Diff": "Switch to: Safe Apply & Diff",
    "\u5207\u6362\u5230\uFF1A\u65B9\u6848\u4E0E\u69FD\u4F4D": "Switch to: Plans & Slots",
    "\u5207\u6362\u5230\uFF1A\u7AE3\u5DE5\u4EA4\u4ED8": "Switch to: Handover",
    "\u5207\u6362\u5230\uFF1A\u8FDE\u63A5\u4E0E\u6478\u5E95": "Switch to: Connect & Discovery",
    "\u521D\u59CB\u5316\u8FDE\u63A5\u672C\u5730\u670D\u52A1\u5F02\u5E38\uFF1A": "Failed to initialize local service: ",
    "\u5220": "Del",
    "\u5220\u9664": "Delete",
    "\u5220\u9664\u5931\u8D25": "Delete failed",
    "\u5220\u9664\u914D\u7F6E\u5931\u8D25": "Failed to delete profile",
    "\u529E\u516C\u7F51": "Office network",
    "\u534E\u4E09 Comware": "H3C Comware",
    "\u534E\u4E09 H3C Comware": "H3C Comware",
    "\u534E\u4E3A Huawei VRP": "Huawei VRP",
    "\u534E\u4E3A VRP \u90E8\u5206\u673A\u578B\uFF08\u5982 CloudEngine / VRPv8\uFF09\u91C7\u7528\u4E24\u9636\u6BB5\u63D0\u4EA4\uFF0C\u63D0\u793A\u7B26\u51FA\u73B0 [*...] \u6216 [~...] \u65F6\u987B\u6267\u884C commit \u624D\u751F\u6548\uFF1B\u4F20\u7EDF VRPv5 \u7ACB\u5373\u751F\u6548\u4F46\u9700 save \u6301\u4E45\u5316\u3002": "Some Huawei VRP models (e.g. CloudEngine / VRPv8) use two-phase commit: when the prompt shows [*...] or [~...], run commit to activate; legacy VRPv5 takes effect immediately but needs save to persist.",
    "\u534E\u4E3A\u4E24\u9636\u6BB5": "Huawei two-phase",
    "\u53EA\u8BFB\u6392\u969C\u7ED3\u8BBA": "Read-only troubleshooting conclusion",
    "\u53EA\u8BFB\u6478\u5E95\u672A\u5B8C\u6210": "Read-only discovery incomplete",
    "\u53EF\u8BFB\u5199\u9879\u76EE": "Read/write project",
    "\u547D\u4E2D\u6CE2\u7279\u7387\uFF1A": "Matched baud rate: ",
    "\u547D\u4EE4\u672A\u88AB\u8BBE\u5907\u63A5\u53D7\uFF0C\u8BF7\u7528 ? \u6216 help \u53EA\u8BFB\u6838\u5BF9\u5F53\u524D\u673A\u578B\u8BED\u6CD5": "The device rejected the command; use ? or help (read-only) to check the syntax for this model",
    "\u547D\u4EE4\u8BED\u6CD5\u4E0D\u88AB\u8BC6\u522B\uFF0C\u5EFA\u8BAE\u7ED3\u5408 ? \u53EA\u8BFB\u63A2\u6D4B\u786E\u8BA4": "Command syntax not recognized; confirm with read-only ? probing",
    "\u56DE\u663E\u51FA\u73B0 IOS \u62A5\u9519\u3001err-disabled \u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A": "Output contains IOS errors, err-disabled, or pending/not-effective hints",
    "\u56DE\u663E\u51FA\u73B0 JetStream \u62A5\u9519\u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A": "Output contains JetStream errors or pending/not-effective hints",
    "\u56DE\u663E\u51FA\u73B0 Maipu OS \u62A5\u9519\u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A": "Output contains Maipu OS errors or pending/not-effective hints",
    "\u56DE\u663E\u51FA\u73B0 RGOS \u62A5\u9519\u3001err-disabled \u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A": "Output contains RGOS errors, err-disabled, or pending/not-effective hints",
    "\u56DE\u663E\u51FA\u73B0 ZTE-ROS \u62A5\u9519\u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A": "Output contains ZTE-ROS errors or pending/not-effective hints",
    "\u56DE\u663E\u51FA\u73B0\u547D\u4EE4\u4E0D\u8BC6\u522B\u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A\uFF0C\u5EFA\u8BAE\u7528 ? / help \u53EA\u8BFB\u63A2\u6D4B": "Output shows an unrecognized command or pending/not-effective hints; probe read-only with ? / help",
    "\u56DE\u663E\u5305\u542B\u544A\u8B66/\u672A\u751F\u6548/\u5F85\u786E\u8BA4\u5173\u952E\u8BCD\uFF0C\u8BF7\u590D\u6838\u5BF9\u5E94\u539F\u59CB\u8F93\u51FA": "Output contains warning/not-effective/pending keywords; review the corresponding raw output",
    "\u56FD\u5185\u52A0\u901F\u6E90 (gh-proxy)": "China mirror (gh-proxy)",
    "\u56FD\u5185\u52A0\u901F\u6E90 (ghfast)": "China mirror (ghfast)",
    "\u5728\u4E24\u9636\u6BB5\u63D0\u4EA4\u6A21\u5F0F\u4E0B\u5C06\u5019\u9009\u914D\u7F6E\u63D0\u4EA4\u81F3\u8FD0\u884C\u914D\u7F6E": "In two-phase commit mode, commit the candidate config to the running config",
    "\u578B\u53F7\u7EBF\u7D22": "Model Hint",
    "\u590D\u5236": "Copy",
    "\u590D\u5236\u539F\u6587": "Copy Original",
    "\u590D\u5236\u5931\u8D25\uFF1A": "Copy failed: ",
    "\u5B58\u5728\u63D0\u9192": "Warning",
    "\u5B89\u5168\u4FDD\u62A4\uFF1A\u5DF2\u62E6\u622A\u975E\u53EA\u8BFB\u547D\u4EE4": "Safety guard: non-read-only command blocked",
    "\u5B9A\u4F4D\u7AEF\u53E3\uFF1A": "Located ports: ",
    "\u5BFC\u5165 JSON \u5931\u8D25": "Failed to import JSON",
    "\u5BFC\u51FA\u4EA4\u4ED8\u5305\u5931\u8D25": "Failed to export handover package",
    "\u5BFC\u51FA\u8131\u654F\u53CD\u9988\u5305\u5931\u8D25": "Failed to export sanitized feedback package",
    "\u5C06 running-config \u4FDD\u5B58\u5230 startup-config": "Save running-config to startup-config",
    "\u5C06 running-config \u5199\u5165 startup-config": "Write running-config to startup-config",
    "\u5C06\u5F53\u524D\u8FD0\u884C\u914D\u7F6E\u4FDD\u5B58\u5230\u542F\u52A8\u914D\u7F6E": "Save the current running config to the startup config",
    "\u5C06\u5F53\u524D\u8FD0\u884C\u914D\u7F6E\u4FDD\u5B58\u81F3\u542F\u52A8\u914D\u7F6E\u6587\u4EF6": "Save the current running config to the startup configuration file",
    "\u5C06\u8FD0\u884C\u914D\u7F6E\u590D\u5236\u5230\u542F\u52A8\u914D\u7F6E\u4EE5\u6301\u4E45\u5316": "Copy the running config to the startup config to persist it",
    "\u5C1A\u672A\u914D\u7F6E AI \u63A5\u53E3\uFF08\u672A\u914D\u7F6E\u65F6\u672C\u5730\u529F\u80FD\u7167\u5E38\u53EF\u7528\uFF09": "AI API not configured yet (local features still work)",
    "\u5C1D\u8BD5\u4FDD\u5B58\u5F53\u524D\u8FD0\u884C\u914D\u7F6E": "Attempt to save the current running config",
    "\u5DF2\u5207\u6362\u81F3\u79BB\u7EBF\u6F14\u793A\u6A21\u5F0F": "Switched to offline demo mode",
    "\u5DF2\u5220\u9664\u81EA\u5B9A\u4E49\u7247\u6BB5": "Custom snippet deleted",
    "\u5DF2\u586B\u5165\u534E\u4E3A\u4E24\u9636\u6BB5\u672A\u63D0\u4EA4 + \u7B56\u7565\u672A\u751F\u6548\u6F14\u793A\u547D\u4EE4": "Loaded Huawei two-phase uncommitted + policy-not-effective demo commands",
    "\u5DF2\u590D\u5236\u539F\u59CB\u7EAF\u6587\u672C": "Copied original plain text",
    "\u5DF2\u590D\u5236\u7EAF\u6587\u672C\u5230\u526A\u8D34\u677F": "Copied plain text to clipboard",
    "\u5DF2\u5B89\u5168\u62E6\u622A": "Blocked safely",
    "\u5DF2\u5C06\u8BBE\u5907\u56DE\u663E\u5E26\u5165 AI \u8BCA\u65AD\u9762\u677F": "Device output carried into the AI diagnosis panel",
    "\u5DF2\u62E6\u622A\u975E\u53EA\u8BFB\u547D\u4EE4": "Non-read-only command blocked",
    "\u5DF2\u662F\u6700\u65B0": "Up to date",
    "\u5DF2\u751F\u6210\u7532\u65B9\u4EA4\u4ED8\u5305\uFF1A": "Client handover package generated: ",
    "\u5DF2\u751F\u6210\u8131\u654F\u8BCA\u65AD\u5305\uFF1A": "Sanitized diagnostic package generated: ",
    "\u5DF2\u786E\u8BA4\u751F\u6548\u7684\u914D\u7F6E\u9879\uFF1A": "Confirmed effective items: ",
    "\u5DF2\u8BC6\u522B": "Recognized",
    "\u5E26\u5165\u53EA\u8BFB\u68C0\u67E5": "Use in Read-Only Check",
    "\u5E38\u89C4\u751F\u6548": "Standard activation",
    "\u5F53\u524D\u4ECD\u5904\u4E8E\u914D\u7F6E\u5B50\u89C6\u56FE\uFF0C\u6CE8\u610F\u5B8C\u6210\u65F6\u9000\u51FA\u81F3\u7279\u6743\u6A21\u5F0F\u5E76\u6838\u9A8C": "Still in a configuration sub-view; exit to privileged mode and verify when done",
    "\u5F53\u524D\u5382\u5546\u7247\u6BB5": "Current Vendor Snippets",
    "\u5F53\u524D\u79BB\u7EBF": "Offline",
    "\u5F85\u4EBA\u5DE5\u6838\u5BF9\u94ED\u724C": "Check the device label manually",
    "\u5F85\u6838\u5BF9\u4FDD\u5B58": "Review & save",
    "\u601D\u79D1 Cisco IOS/IOS-XE": "Cisco IOS/IOS-XE",
    "\u601D\u79D1 IOS": "Cisco IOS",
    "\u601D\u79D1\u672A\u751F\u6548": "Cisco not effective",
    "\u6253\u5F00\u6D4F\u89C8\u5668\u5931\u8D25": "Failed to open browser",
    "\u6309\u8BE5\u8BBE\u5907\u89C4\u5212\u751F\u6210\u57FA\u7840\u547D\u4EE4\u5E76\u9001\u5165\u5B89\u5168\u4E0B\u53D1\u89C6\u56FE": "Generate basic commands from this device plan and send to Safe Apply",
    "\u63A2\u6D4B\u5931\u8D25": "Probe failed",
    "\u63A5\u53E3\u914D\u7F6E\u5B8C\u6210\u540E\u68C0\u67E5\u662F\u5426\u9700\u8981 undo shutdown": "After interface configuration, check whether undo shutdown is needed",
    "\u63A5\u53E3\u914D\u7F6E\u5B8C\u6210\u540E\u786E\u8BA4\u662F\u5426\u9700\u8981 no shutdown / undo shutdown \u542F\u7528\u7AEF\u53E3": "After interface configuration, confirm whether no shutdown / undo shutdown is needed",
    "\u63A5\u53E3\u914D\u7F6E\u5B8C\u6210\u540E\u786E\u8BA4\u662F\u5426\u9700\u8981 no shutdown \u542F\u7528\u7AEF\u53E3": "After interface configuration, confirm whether no shutdown is needed",
    "\u63A5\u53E3\u914D\u7F6E\u5B8C\u6210\u540E\u786E\u8BA4\u662F\u5426\u9700\u8981 undo shutdown \u542F\u7528\u7AEF\u53E3": "After interface configuration, confirm whether undo shutdown is needed",
    "\u63D0\u793A\u7B26\u51FA\u73B0\u53D8\u66F4\u672A\u63D0\u4EA4\u6807\u8BB0\uFF0C\u8BF7\u6838\u67E5\u662F\u5426\u9700\u8981\u63D0\u4EA4/\u786E\u8BA4": "The prompt shows an uncommitted change marker; check whether commit/confirm is needed",
    "\u63D0\u793A\u7B26\u542B\u672A\u63D0\u4EA4\u6807\u8BB0 [*...]": "Prompt contains uncommitted marker [*...]",
    "\u6545\u969C\u8BCA\u65AD": "Fault diagnosis",
    "\u65B0\u5EFA\u5931\u8D25": "Create failed",
    "\u65B0\u5EFA\u5F31\u7535\u95F4": "New Weak-Current Room",
    "\u65E0\u5BC6\u94A5": "No key",
    "\u65E0\u9700\u989D\u5916\u67E5\u8BE2\u5373\u5F97\u51FA\u7ED3\u8BBA\u3002": "Concluded without additional queries.",
    "\u65E5\u5FD7\u663E\u793A\uFF1A\u5207\u6362\u4E3A\u7EAF\u6587\u672C": "Log display: switch to plain text",
    "\u65E5\u5FD7\u663E\u793A\uFF1A\u5F00\u542F\u5173\u952E\u5B57\u9AD8\u4EAE": "Log display: enable keyword highlighting",
    "\u663E\u793A": "Display",
    "\u6682\u65E0\u53EF\u5BF9\u6BD4\u7684\u914D\u7F6E\u5FEB\u7167": "No configuration snapshots to compare",
    "\u6682\u65E0\u53EF\u5E26\u5165\u7684\u547D\u4EE4": "No commands to carry over",
    "\u6682\u65E0\u89C4\u5212\u69FD\u4F4D\uFF0C\u8BF7\u70B9\u51FB\u53F3\u4E0A\u89D2\u65B0\u5EFA\u6216\u62D6\u5165 .json \u89C4\u5212\u6587\u4EF6\u3002": "No plan slots yet. Click New at the top right or drag in a .json plan file.",
    "\u6696\u7C73\u767D\u67D4\u548C\u6D45\u8272\u4E3B\u9898": "Warm off-white soft light theme",
    "\u66F4\u65B0\u6E90\u8BBE\u7F6E\u5DF2\u4FDD\u5B58\u81F3\u672C\u673A": "Update source settings saved locally",
    "\u672A\u547D\u540D\u9879\u76EE": "Untitled Project",
    "\u672A\u5728\u672C\u6B21\u56DE\u663E\u4E2D\u5339\u914D\u5230\u8BE5 MAC / IP / \u5173\u952E\u5B57\u3002": "No match for that MAC / IP / keyword in this output.",
    "\u672A\u586B\u4E3B\u673A": "No host",
    "\u672A\u586B\u5199\uFF0C\u5C06\u56DE\u9000 GitHub \u76F4\u8FDE": "not set; falling back to GitHub direct",
    "\u672A\u586B\u7AD9\u70B9": "No site",
    "\u672A\u627E\u5230\u5339\u914D\u7684\u89C6\u56FE\u3001\u4E3B\u9898\u6216\u547D\u4EE4": "No matching views, themes or commands",
    "\u672A\u68C0\u51FA\u5F02\u5E38\u6307\u6807\u3002": "No abnormal indicators found.",
    "\u672A\u68C0\u6D4B\u5230\u672C\u673A COM \u53E3": "No local COM port detected",
    "\u672A\u77E5/\u901A\u7528": "Unknown / Generic",
    "\u672A\u77E5\u6E90": "Unknown source",
    "\u672A\u77E5\u9519\u8BEF": "Unknown error",
    "\u672A\u9009\u4E32\u53E3": "No serial port selected",
    "\u672A\u914D\u7F6E\u5BC6\u94A5\uFF08\u672C\u5730\u529F\u80FD\u7167\u5E38\u53EF\u7528\uFF09": "No API Key configured (local features still work)",
    "\u672C\u5730\u514D\u5BC6\u94A5\u6A21\u5F0F": "Local keyless mode",
    "\u672C\u5730\u72B6\u6001\u5DF2\u5237\u65B0": "Local state refreshed",
    "\u67E5 CPU / \u5185\u5B58": "CPU / Memory",
    "\u67E5 MAC / ARP": "MAC / ARP",
    "\u67E5\u5149\u6A21\u5757\u529F\u7387": "Optical Power",
    "\u67E5\u63A5\u53E3\u72B6\u6001": "Interface Status",
    "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF": "Spanning Tree / Loop",
    "\u67E5\u770B\u672C\u9879\u539F\u59CB\u56DE\u663E": "View raw output for this category",
    "\u67E5\u770B\u8131\u654F\u56DE\u663E\u6458\u8981": "View sanitized output summary",
    "\u684C\u9762\u6A21\u5F0F": "Desktop mode",
    "\u68C0\u6D4B\u5230\u4E24\u9636\u6BB5\u914D\u7F6E\u4FEE\u6539\u672A\u63D0\u4EA4\u6807\u8BB0 [*...]\uFF0C\u9700\u4EBA\u5DE5\u786E\u8BA4\u6267\u884C\u63D0\u4EA4\u547D\u4EE4": "Uncommitted two-phase config marker [*...] detected; confirm and run the commit command",
    "\u68C0\u6D4B\u5230\u4E24\u9636\u6BB5\u914D\u7F6E\u89C6\u56FE [~...]\uFF0C\u8BF7\u7559\u610F\u662F\u5426\u9700\u8981 commit \u751F\u6548": "Two-phase config view [~...] detected; check whether commit is needed",
    "\u68C0\u6D4B\u5230\u544A\u8B66\u6216\u5F85\u786E\u8BA4/\u672A\u751F\u6548\u63D0\u793A": "Warning or pending/not-effective hints detected",
    "\u68C0\u6D4B\u5230\u63A5\u53E3\u5904\u4E8E\u7BA1\u7406\u5173\u95ED\u72B6\u6001\uFF0C\u8BF7\u786E\u8BA4\u662F\u5426\u6F0F\u6267\u884C no shutdown": "Interface is administratively down; confirm whether no shutdown was missed",
    "\u68C0\u6D4B\u5230\u63A5\u53E3\u5904\u4E8E\u7BA1\u7406\u5173\u95ED\u72B6\u6001\uFF0C\u8BF7\u786E\u8BA4\u662F\u5426\u9700\u8981\u542F\u7528\u7AEF\u53E3": "Interface is administratively down; confirm whether it needs to be enabled",
    "\u6B63\u5728\u5206\u6790\u8BBE\u5907\u56DE\u663E...": "Analyzing device output...",
    "\u6B63\u5728\u5206\u6B65\u6267\u884C\u53EA\u8BFB\u6392\u969C\u67E5\u8BE2...": "Running read-only troubleshooting queries step by step...",
    "\u6B63\u5728\u591A\u6E90\u987A\u5E8F\u68C0\u67E5\u65B0\u7248\u672C...": "Checking for updates across sources...",
    "\u6B63\u5728\u6267\u884C\u53EA\u8BFB\u4F53\u68C0...": "Running read-only health check...",
    "\u6B63\u5728\u6267\u884C\u53EA\u8BFB\u8BBE\u5907\u6478\u5E95...": "Running read-only device discovery...",
    "\u6B63\u5728\u63A2\u6D4B\u901A\u9053\u63D0\u793A\u7B26...": "Probing channel prompt...",
    "\u6B63\u5728\u6D4B\u8BD5\u6A21\u578B\u63A5\u53E3\u8FDE\u901A\u6027...": "Testing model API connectivity...",
    "\u6B63\u5728\u751F\u6210 A4 \u9A8C\u6536\u62A5\u544A\u9884\u89C8...": "Generating A4 acceptance report preview...",
    "\u6B63\u5728\u751F\u6210\u89C4\u5212\u8349\u6848...": "Generating draft plan...",
    "\u6B63\u5728\u8F6C\u6362\u76EE\u6807\u54C1\u724C\u914D\u7F6E...": "Translating target vendor configuration...",
    "\u6D4F\u89C8\u5668\u6A21\u5F0F": "Browser mode",
    "\u70B9\u51FB\u300C\u4E00\u952E\u586B\u5165\u5F53\u524D\u65B9\u6848\u300D\u4EC5\u4F1A\u56DE\u586B\u5230\u5F53\u524D\u8868\u5355\u4E0E JSON \u7F16\u8F91\u533A\uFF0C\u4E0D\u4F1A\u81EA\u52A8\u8986\u76D6\u78C1\u76D8\u6587\u4EF6\u6216\u4E0B\u53D1\u5230\u8BBE\u5907\u3002": 'Clicking "Fill Current Plan" only fills the form and JSON editor; it will not overwrite disk files or apply to devices.',
    "\u7248\u672C\u6458\u8981": "Version Summary",
    "\u751F\u6210\u89C4\u5212\u8349\u6848\u5931\u8D25": "Failed to generate draft plan",
    "\u751F\u6210\u9A8C\u6536\u62A5\u544A\u9884\u89C8\u5931\u8D25": "Failed to generate acceptance report preview",
    "\u793A\u4F8B\u4FDD\u62A4": "Example (protected)",
    "\u793A\u4F8B\u4FDD\u62A4\uFF08\u53EF\u6539\u4E0D\u53EF\u5220\uFF09": "Example protected (editable, not deletable)",
    "\u79BB\u7EBF\u6A21\u5F0F\u63D0\u793A\uFF1A": "Offline mode notice: ",
    "\u79BB\u7EBF\u8DF3\u8FC7": "Offline, skipped",
    "\u7C7B\u578B\uFF1A": "Type: ",
    "\u7EAF\u6587\u672C": "Plain Text",
    "\u81EA\u52A8\u53EA\u8BFB\u6392\u969C\u5931\u8D25": "Read-only troubleshooting failed",
    "\u81EA\u52A8\u8DDF\u968F Windows \u6D45\u8272/\u6DF1\u8272\u8BBE\u7F6E": "Follow Windows light/dark setting",
    "\u81EA\u52A8\uFF08\u56FD\u5185\u955C\u50CF\u4F18\u5148 \u2192 GitHub \u76F4\u8FDE\u515C\u5E95\uFF09": "Auto (China mirror first \u2192 GitHub direct fallback)",
    "\u81EA\u52A8\uFF08\u81EA\u5B9A\u4E49\u4F18\u5148 \u2192 \u56FD\u5185\u955C\u50CF \u2192 GitHub \u76F4\u8FDE\u515C\u5E95\uFF09": "Auto (custom first \u2192 China mirror \u2192 GitHub direct fallback)",
    "\u81EA\u5B9A\u4E49": "Custom",
    "\u81EA\u5B9A\u4E49 OpenAI \u517C\u5BB9\u7F51\u5173": "Custom OpenAI-compatible Gateway",
    "\u81EA\u5B9A\u4E49\u52A0\u901F\u6E90": "Custom mirror",
    "\u8981\u70B9\u6458\u8981\uFF1A": "Key points: ",
    "\u89C4\u5212 B \u680B 3 \u5C42\u5F31\u7535\u95F4\uFF1A\u529E\u516C\u7F51 VLAN 10\uFF08192.168.10.0/24\uFF09\u3001\u76D1\u63A7\u7F51 VLAN 20\uFF08192.168.20.0/24\uFF09\u3001\u8BBF\u5BA2 Wi-Fi VLAN 30\uFF08192.168.30.0/24\uFF09\u3001\u7BA1\u7406\u7F51 VLAN 99\uFF08192.168.99.0/24\uFF09\uFF1B1 \u53F0\u534E\u4E3A\u6838\u5FC3\u4EA4\u6362\u673A CORE-B3\uFF0C2 \u53F0\u63A5\u5165\u4EA4\u6362\u673A ACC-B3-1/2\uFF0C\u4E0A\u8054 Trunk \u653E\u884C\u5168\u90E8\u4E1A\u52A1\u548C\u7BA1\u7406 VLAN\u3002": "Plan Building B 3F weak-current room: Office VLAN 10 (192.168.10.0/24), CCTV VLAN 20 (192.168.20.0/24), Guest Wi-Fi VLAN 30 (192.168.30.0/24), Management VLAN 99 (192.168.99.0/24); one Huawei core switch CORE-B3 and two access switches ACC-B3-1/2, uplink Trunk allowing all service and management VLANs.",
    "\u89C4\u5212\u8349\u6848\u5DF2\u586B\u5165\u7F16\u8F91\u533A\uFF0C\u8BF7\u6838\u5BF9\u540E\u624B\u52A8\u70B9\u51FB\u300C\u4FDD\u5B58\u65B9\u6848\u300D": 'Draft plan filled into the editor; review it and click "Save Plan" manually',
    "\u89C6\u56FE": "View",
    "\u89C6\u56FE\u89C4\u5219\uFF1A": "View rules: ",
    "\u8BBE\u5907\u4E0D\u652F\u6301\u5DF2\u8DF3\u8FC7": "Unsupported, skipped",
    "\u8BBE\u5907\u52A8\u4F5C\uFF1A": "Device actions: ",
    "\u8BC6\u522B\u54C1\u724C\u65B9\u8A00": "Detected Vendor Dialect",
    "\u8BC6\u522B\u63D0\u793A\u7B26\uFF1A": "Detected prompt: ",
    "\u8BE5\u515C\u5E95\u65B9\u8A00\u4EC5\u4F5C\u6700\u540E\u5C1D\u8BD5\uFF0C\u82E5\u8BBE\u5907\u4E3A\u534E\u4E3A/\u534E\u4E09\u98CE\u683C\u8BF7\u6539\u7528\u5BF9\u5E94\u54C1\u724C JSON \u6216\u63D0\u4EA4\u65B0 JSON\u3002": "Use this fallback dialect only as a last resort; if the device is Huawei/H3C-style, switch to the matching vendor JSON or submit a new JSON.",
    "\u8BF7\u5148\u5728\u4E0B\u62C9\u6846\u9009\u62E9\u4E24\u4E2A\u8981\u5BF9\u6BD4\u7684\u5FEB\u7167\u6587\u4EF6": "Select two snapshot files to compare first",
    "\u8BF7\u5148\u586B\u5199\u6545\u969C\u73B0\u8C61\u63CF\u8FF0": "Enter the symptom description first",
    "\u8BF7\u5148\u751F\u6210 A4 \u9A8C\u6536\u62A5\u544A\u9884\u89C8": "Generate the A4 acceptance report preview first",
    "\u8BF7\u5148\u8F93\u5165\u5F85\u4E0B\u53D1\u7684 CLI \u547D\u4EE4": "Enter the CLI commands to apply first",
    "\u8BF7\u5148\u8F93\u5165\u65B0\u65B9\u6848\u6587\u4EF6\u540D": "Enter a new plan filename first",
    "\u8BF7\u5148\u8F93\u5165\u9879\u76EE\u89C4\u5212\u9700\u6C42\u63CF\u8FF0": "Enter the project planning requirements first",
    "\u8BF7\u586B\u5199\u7247\u6BB5\u540D\u79F0\u548C\u53EA\u8BFB\u547D\u4EE4": "Enter the snippet name and read-only command",
    "\u8BF7\u6C42\u5931\u8D25": "Request failed",
    "\u8BFB\u53D6\u65B9\u6848\u5931\u8D25": "Failed to read plan",
    "\u8C03\u7528\u6253\u5370\u5931\u8D25\uFF1A": "Print failed: ",
    "\u8FC8\u666E Maipu OS": "Maipu OS",
    "\u8FC8\u666E Maipu OS \u91C7\u7528\u7C7B Cisco CLI\uFF0C\u591A\u6570\u547D\u4EE4\u5373\u65F6\u751F\u6548\uFF1B\u63A5\u53E3\u9ED8\u8BA4\u53EF\u80FD\u5904\u4E8E shutdown\uFF0C\u914D\u7F6E\u5B8C\u6210\u540E\u9700\u6267\u884C write \u4FDD\u5B58\u3002": "Maipu Maipu OS uses a Cisco-like CLI; most commands take effect immediately, interfaces may default to shutdown, and write is required to save.",
    "\u8FC8\u666E\u8BBE\u5907\u90E8\u5206\u578B\u53F7\u9ED8\u8BA4\u7BA1\u7406\u5730\u5740\u4E0E\u53E3\u4EE4\u8F83\u7279\u6B8A\uFF0C\u53EF\u5148\u7528 ? / help \u53EA\u8BFB\u63A2\u6D4B\u547D\u4EE4\u6811\u3002": "Some Maipu models have unusual default management addresses and passwords; probe the command tree read-only with ? / help first.",
    "\u8FDE\u63A5\u672A\u901A\u8FC7\uFF1A": "Connection failed: ",
    "\u8FFD\u52A0\u5230\u547D\u4EE4\u6846": "Append to Commands",
    "\u9000\u51FA\u914D\u7F6E\u89C6\u56FE\u6216\u4E0B\u53D1\u5B8C\u6BD5\u65F6\uFF0C\u82E5\u63D0\u793A\u7B26\u542B\u672A\u63D0\u4EA4\u6807\u8BB0\u6216\u5B58\u5728\u7B56\u7565\u672A\u5E94\u7528\uFF0C\u63D0\u793A\u4EBA\u5DE5\u786E\u8BA4\u8865\u53D1": "On exiting the config view or after apply, prompt for manual confirmation to resend if the prompt shows an uncommitted marker or a policy is unapplied",
    "\u9001\u5165\u4E0B\u53D1": "Send to Apply",
    "\u901A\u7528 / \u51B7\u95E8 CLI": "Generic / Uncommon CLI",
    "\u901A\u9053\u5C31\u7EEA": "Channel ready",
    "\u901F\u67E5": "Quick Reference",
    "\u90E8\u5206\u7B56\u7565/QoS \u89C6\u56FE\u9700\u5E94\u7528\u7ED1\u5B9A\u6216\u9000\u51FA\u89C6\u56FE\u540E\u624D\u751F\u6548": "Some policy/QoS views take effect only after applying a binding or exiting the view",
    "\u914D\u7F6E\u4E0B\u53D1\u4E0E\u751F\u6548\u6838\u9A8C": "applying configuration and verifying activation",
    "\u914D\u7F6E\u5BF9\u6BD4\uFF1A\u5DF2\u5C31\u7EEA": "Diff: Ready",
    "\u914D\u7F6E\u7FFB\u8BD1": "Config translation",
    "\u914D\u7F6E\u7FFB\u8BD1\u5931\u8D25": "Config translation failed",
    "\u9510\u6377 RGOS \u91C7\u7528\u7C7B Cisco CLI\uFF0C\u591A\u6570\u547D\u4EE4\u5373\u65F6\u751F\u6548\uFF1B\u63A5\u53E3\u9ED8\u8BA4\u53EF\u80FD\u5904\u4E8E shutdown\uFF0CVLAN \u7B49\u89C6\u56FE\u5728\u9000\u51FA\u540E\u624D\u5B8C\u5168\u843D\u76D8\uFF0C\u7ED3\u675F\u9700\u6267\u884C write \u4FDD\u5B58\u3002": "Ruijie RGOS uses a Cisco-like CLI; most commands take effect immediately, interfaces may default to shutdown, VLAN views commit only after exit, and write is required at the end.",
    "\u9510\u6377 Ruijie RGOS": "Ruijie RGOS",
    "\u9632\u5931\u8054\u7EA2\u7EBF\u62E6\u622A": "Disconnect red-line block",
    "\u9700\u4EBA\u5DE5\u786E\u8BA4": "Manual confirmation required",
    "\u975E\u53EA\u8BFB\u547D\u4EE4": "Non-read-only command",
    "\u9762\u5411\u51B7\u95E8/\u672A\u77E5\u54C1\u724C\u4EA4\u6362\u673A\u7684\u515C\u5E95\u65B9\u8A00\uFF1A\u517C\u5BB9\u7C7B Cisco \u7684 show / configure terminal / write \u8BED\u6CD5\uFF0C\u5E76\u7ED3\u5408\u53EA\u8BFB\u63A2\u6D4B\u4E0E\u6539\u540E\u6838\u9A8C\u515C\u5E95\u9632\u6B62\u672A\u751F\u6548\u3002": "Fallback dialect for uncommon/unknown switches: compatible with Cisco-like show / configure terminal / write syntax, combined with read-only probing and post-apply verification.",
    "\u9879\u76EE": "Project",
    "\u9884\u5BA1\u5B89\u5168": "Preflight safe",
    "\u9884\u5BA1\u901A\u8FC7": "Preflight passed",
    "\u9884\u6F14\u68C0\u67E5": "dry-run check",
    "\u9884\u6F14\u68C0\u67E5\u5B8C\u6210": "Dry-run complete",
    "\u9884\u89C8\u751F\u6210\u5931\u8D25": "Preview generation failed",
    "\u98CE\u9669\u63D0\u9192": "Risk warning",
    "\u9AD8\u4EAE": "Highlight",
    "\u9AD8\u5371\u5F02\u5E38": "Critical",
    "\u9AD8\u5371\u98CE\u9669": "High risk",
    "\u9ED8\u8BA4\u793A\u4F8B\u65B9\u6848": "Default example plan",
    "\uFF08\u5DF2\u81EA\u52A8\u8865\u53D1\uFF09": "(auto-sent)",
    "\uFF08\u5F85\u4EBA\u5DE5\u786E\u8BA4\uFF09": "(pending manual confirmation)",
    "\u7AEF\u53E3\u72B6\u6001\u4F53\u68C0": "Port Status Check",
    "PoE \u4F9B\u7535\u4F53\u68C0": "PoE Power Check",
    "MAC/ARP \u8868\u4F53\u68C0": "MAC/ARP Table Check",
    "STP \u751F\u6210\u6811\u4F53\u68C0": "STP Spanning Tree Check",
    "\u5176\u4ED6\u4F53\u68C0": "Other Check",
    "\u7AEF\u53E3\u5904\u4E8E err-disable / error-down \u72B6\u6001": "Port is in err-disable / error-down state",
    "\u68C0\u6D4B\u5230\u975E\u96F6 CRC / FCS \u9519\u5305": "Non-zero CRC / FCS errors detected",
    "PoE \u8FC7\u8F7D / \u8FC7\u6D41 / \u4F9B\u7535\u88AB\u62D2\u7EDD": "PoE overload / over-current / power denied",
    "\u68C0\u6D4B\u5230\u73AF\u8DEF\uFF08loopback detected / loopback error\uFF09": "Loopback detected (loopback detected / loopback error)",
    "\u5149\u6A21\u5757\u6536\u5149\u529F\u7387\u504F\u4F4E\u544A\u8B66\uFF08rx power low\uFF09": "Optical module RX power low alarm",
    "STP \u7AEF\u53E3\u5904\u4E8E\u963B\u585E/\u4E22\u5F03\u72B6\u6001\uFF08DISCARDING / BLOCKING / BLK\uFF09": "STP port is discarding/blocking (DISCARDING / BLOCKING / BLK)",
    "\u98CE\u6247\u6216\u6E29\u5EA6\u544A\u8B66": "Fan or temperature alarm",
    "\u7AEF\u53E3\u5904\u4E8E down / administratively down \u72B6\u6001": "Port is down / administratively down",
    "\u672A\u80FD\u6293\u53D6\u6539\u540E\u8FD0\u884C\u914D\u7F6E after.cfg\uFF0C\u65E0\u6CD5\u786E\u8BA4\u8BE5\u914D\u7F6E\u9879\u662F\u5426\u751F\u6548": "Could not fetch the after running config (after.cfg); activation cannot be confirmed for this item",
    "\u8BBE\u5907\u56DE\u663E\u542B\u544A\u8B66/\u672A\u5E94\u7528\u63D0\u793A\uFF0C\u4E14\u6539\u540E\u8FD0\u884C\u914D\u7F6E after.cfg \u4E2D\u672A\u627E\u5230\u8BE5\u914D\u7F6E\u9879": "Device output contains warning/not-applied hints, and this item was not found in after.cfg",
    "\u6700\u7EC8\u63D0\u793A\u7B26\u4ECD\u542B\u672A\u63D0\u4EA4\u6807\u8BB0\uFF0C\u6539\u540E\u8FD0\u884C\u914D\u7F6E after.cfg \u4E2D\u672A\u627E\u5230\u8BE5\u914D\u7F6E\u9879\uFF08\u53EF\u80FD\u672A\u63D0\u4EA4\u751F\u6548\uFF09": "Final prompt still shows an uncommitted marker; this item was not found in after.cfg (it may not be committed yet)",
    "\u6539\u540E\u8FD0\u884C\u914D\u7F6E after.cfg \u4E2D\u672A\u627E\u5230\u8BE5\u914D\u7F6E\u9879\uFF08\u53EF\u80FD\u88AB\u8BBE\u5907\u5FFD\u7565\u6216\u8BED\u6CD5\u4E0D\u5339\u914D\uFF09": "This item was not found in after.cfg (the device may have ignored it or the syntax does not match)",
    "\u672A\u80FD\u6293\u53D6\u6539\u540E\u8FD0\u884C\u914D\u7F6E after.cfg\uFF0C\u6539\u540E\u6838\u9A8C\u7ED3\u679C\u4EC5\u4F9B\u53C2\u8003": "Could not fetch the after running config (after.cfg); verification results are for reference only",
    "dry_run \u9884\u5BA1\u6A21\u5F0F\uFF1A\u672A\u5411\u8BBE\u5907\u53D1\u9001\u4EFB\u4F55\u5199\u547D\u4EE4\uFF0C\u6539\u540E\u6838\u9A8C\u672A\u6267\u884C": "dry_run preflight mode: no write command was sent to the device and post-apply verification was skipped",
    "\u672A\u914D\u7F6E AI API Key\uFF0C\u672C\u5730\u4E32\u53E3/\u4F53\u68C0/Diff/\u6253\u5305\u529F\u80FD\u4E0D\u53D7\u5F71\u54CD": "AI API Key is not configured; local serial/health-check/Diff/packaging features are unaffected",
    "\u5F53\u524D\u5904\u4E8E\u79BB\u7EBF\u6216\u7F51\u7EDC\u53D7\u9650\u73AF\u5883\uFF0C\u672A\u80FD\u8FDE\u63A5\u66F4\u65B0\u6E90\uFF0C\u672C\u5730\u5168\u90E8\u529F\u80FD\u6B63\u5E38\u53EF\u7528": "Currently offline or network-restricted; could not reach the update source, and all local features work normally",
    "\u547D\u4EE4\u5217\u8868\u4E3A\u7A7A\uFF0C\u65E0\u53EF\u4E0B\u53D1\u5185\u5BB9": "Command list is empty; nothing to apply",
    "\u975E dry_run \u6A21\u5F0F\u5FC5\u987B\u63D0\u4F9B\u4E32\u53E3\u3001SSH \u6216 Mock \u4F20\u8F93\u5C42": "A serial, SSH or Mock transport is required for non-dry_run mode",
    "AI \u672A\u8FD4\u56DE\u5408\u6CD5\u7684\u89C4\u5212 JSON \u5BF9\u8C61\uFF0C\u8BF7\u8865\u5145\u63CF\u8FF0\u540E\u91CD\u8BD5": "AI did not return a valid plan JSON object; add more detail and retry",
    "AI \u751F\u6210\u7684\u89C4\u5212\u7F3A\u5C11 project \u9879\u76EE\u540D\u79F0": "AI-generated plan is missing the project name",
    "AI \u8FD4\u56DE\u7ED3\u679C\u4E2D\u7F3A\u5C11\u6709\u6548\u7684 plan \u89C4\u5212\u5BF9\u8C61": "AI response is missing a valid plan object",
    "\u5F53\u524D\u6FC0\u6D3B\u6A21\u578B": "Active model",
    "\u667A\u8C31 GLM": "Zhipu GLM",
    "\u901A\u4E49\u5343\u95EE": "Qwen",
    "\u672C\u5730 Ollama": "Local Ollama",
    "\u672C\u5730 LM Studio": "Local LM Studio",
    "\u81EA\u5B9A\u4E49 OpenAI \u517C\u5BB9": "Custom OpenAI-compatible",
    "<div class='muted mt-6'>\u65E0\u6B65\u9AA4\u8F93\u51FA</div>": "<div class='muted mt-6'>No step output</div>",
    "\u5F53\u524D\u7CFB\u7EDF\u672A\u68C0\u6D4B\u5230 WebView2 Runtime\uFF0C\u5DF2\u81EA\u52A8\u5207\u6362\u4E3A\u7EAF\u6D4F\u89C8\u5668\u517C\u5BB9\u6A21\u5F0F\uFF0C\u5168\u90E8\u529F\u80FD\u53EF\u6B63\u5E38\u4F7F\u7528\u3002": "WebView2 Runtime was not detected; switched to pure-browser compatibility mode. All features work normally.",
    "\u7F3A\u5C11 profile \u6216 profiles \u5B57\u6BB5": "Missing profile or profiles field",
    "\u7F3A\u5C11 AI \u670D\u52A1 base_url": "Missing AI service base_url",
    "\u4E0D\u652F\u6301\u7684\u66F4\u65B0\u6E90\u7C7B\u578B\uFF08\u4EC5\u652F\u6301 auto / github / custom\uFF09": "Unsupported update source (only auto / github / custom)",
    "\u81EA\u5B9A\u4E49\u52A0\u901F\u524D\u7F00\u5FC5\u987B\u4EE5 https:// \u6216 http:// \u5F00\u5934": "Custom mirror prefix must start with https:// or http://",
    "\u68C0\u6D4B\u5230\u901A\u7528\u672A\u63D0\u4EA4\u63D0\u793A\u7B26\u6807\u8BB0 [*...]\uFF0C\u914D\u7F6E\u53EF\u80FD\u5C1A\u672A\u63D0\u4EA4\u751F\u6548": "Generic uncommitted prompt marker [*...] detected; the configuration may not be committed yet",
    "\u68C0\u6D4B\u5230\u901A\u7528\u4E24\u9636\u6BB5\u914D\u7F6E\u89C6\u56FE\u63D0\u793A\u7B26 [~...]\uFF0C\u8BF7\u7559\u610F\u662F\u5426\u9700\u8981\u63D0\u4EA4/\u786E\u8BA4": "Generic two-phase config view prompt [~...] detected; check whether commit/confirm is needed",
    "\u547D\u4EE4\u4E3A\u7A7A\uFF0C\u62D2\u7EDD\u6267\u884C": "Empty command rejected",
    "\u5168\u90E8": "All",
    "\u63A5\u53E3": "Interfaces",
    "\u7F3A\u5C11 text \u6216 plan \u5B57\u6BB5": "Missing text or plan field",
    "\u7F3A\u5C11 file \u53C2\u6570": "Missing file parameter",
    "\u6587\u4EF6\u540D\u8FC7\u957F": "Filename too long",
    "\u6587\u4EF6\u540D\u5305\u542B\u975E\u6CD5\u8DEF\u5F84\u5B57\u7B26": "Filename contains illegal path characters",
    "\u6587\u4EF6\u540D\u975E\u6CD5": "Invalid filename",
    "\u4EC5\u5141\u8BB8\u4E0B\u8F7D .zip \u538B\u7F29\u5305": "Only .zip archives may be downloaded",
    "\u7F3A\u5C11 port_name": "Missing port_name",
    "\u7F3A\u5C11 host": "Missing host",
    "\u7F3A\u5C11\u6709\u6548\u4F20\u8F93\u5C42\u53C2\u6570\uFF08mock / serial port_name / ssh host\uFF09": "Missing valid transport parameters (mock / serial port_name / ssh host)",
    "\u7F3A\u5C11\u6709\u6548\u4F20\u8F93\u5C42\u53C2\u6570": "Missing valid transport parameters",
    "\u53EA\u8BFB\u62A4\u680F\u62E6\u622A": "Blocked by read-only guard",
    "\u7F3A\u5C11 vendor_id": "Missing vendor_id",
    "kind \u4EC5\u652F\u6301 handover \u6216 feedback": "kind only supports handover or feedback",
    "\u4E0B\u8F7D\u6587\u4EF6\u4E0D\u5B58\u5728": "Download file does not exist",
    "\u8BF7\u586B\u5199\u6545\u969C\u73B0\u8C61\u63CF\u8FF0": "Please enter the symptom description",
    "\u7F3A\u5C11\u6709\u6548\u8BBE\u5907\u8FDE\u63A5\u53C2\u6570": "Missing valid device connection parameters",
    "\u7F3A\u5C11 active_profile": "Missing active_profile",
    "\u7F3A\u5C11\u8981\u5220\u9664\u7684 profile id": "Missing profile id to delete",
    "\u89C4\u5212\u5BF9\u8C61\u5FC5\u987B\u662F JSON Object": "Plan object must be a JSON Object",
    "\u8BF7\u586B\u5199\u9879\u76EE\u89C4\u5212\u9700\u6C42\u63CF\u8FF0": "Please enter the project planning requirements",
    "\u5DF2\u8FBE\u5230\u6700\u5927\u6392\u67E5\u6B65\u6570\uFF0C\u8BF7\u7ED3\u5408\u4E0A\u65B9\u53EA\u8BFB\u56DE\u663E\u4EBA\u5DE5\u786E\u8BA4\u3002": "Maximum troubleshooting steps reached; review the read-only output above manually.",
    "\u8BF7\u7ED3\u5408\u4E0A\u65B9\u5404\u6B65\u53EA\u8BFB\u56DE\u663E\u4EBA\u5DE5\u5206\u6790\u3002": "Please analyze the read-only output from the steps above manually.",
    "\u6A21\u578B\u672A\u8FD4\u56DE\u6807\u51C6 JSON\uFF0C\u5DF2\u6309\u539F\u59CB\u56DE\u590D\u8FD4\u56DE\uFF0C\u8BF7\u4EBA\u5DE5\u6838\u5BF9\u914D\u7F6E\u8BED\u4E49\u3002": "The model did not return valid JSON; returning the raw reply. Review the configuration semantics manually.",
    "\u6A21\u578B\u672A\u6309 JSON \u683C\u5F0F\u8FD4\u56DE\uFF0C\u5DF2\u505C\u6B62\u81EA\u52A8\u67E5\u8BE2\uFF0C\u8BF7\u4EBA\u5DE5\u6838\u67E5\u3002": "The model did not reply in JSON; automatic querying stopped. Check manually.",
    "\u5F53\u524D\u5DF2\u662F\u6700\u65B0\u7248\u672C": "Already up to date",
    "\u53D1\u73B0\u65B0\u7248\u672C": "New version available",
    "\u5207\u6362\u4E3A\u7B80\u4F53\u4E2D\u6587\u754C\u9762": "Switch to Simplified Chinese UI",
    "\u5207\u6362\u4E3A\u82F1\u6587\u754C\u9762": "Switch to English UI",
    "\u754C\u9762\u8BED\u8A00\u5207\u6362": "UI language",
    // v2.3.0 导入导出与桌面端导航搜索入口条
    "\u4E0B\u8F7D\u5BFC\u5165\u6A21\u677F": "Import Template",
    "\u652F\u6301\u591A\u8868 .xlsx \u6216\u4E00\u4E2A/\u591A\u4E2A .csv\uFF08\u81EA\u52A8\u8BC6\u522B UTF-8 / GBK \u7F16\u7801\uFF09": "Supports multi-sheet .xlsx or one/multiple .csv files (auto-detects UTF-8 / GBK)",
    "\u5BFC\u5165 Excel / CSV": "Import Excel / CSV",
    "\u4E0B\u8F7D\u6807\u51C6\u591A\u8868 .xlsx \u5BFC\u5165\u6A21\u677F\uFF08\u8BBE\u5907\u6E05\u5355 / VLAN\u89C4\u5212 / \u7AEF\u53E3\u6620\u5C04\uFF09": "Download standard multi-sheet .xlsx import template (Devices / VLANs / Ports)",
    "\u8868\u683C\u5BFC\u5165\u9884\u89C8\uFF08.xlsx \u591A\u5DE5\u4F5C\u8868 / \u591A CSV \u6279\u91CF\uFF09": "Table Import Preview (multi-sheet .xlsx / batch .csv)",
    "\u7B49\u5F85\u89E3\u6790...": "Parsing...",
    "\u91CD\u65B0\u9009\u62E9\u6587\u4EF6": "Choose Files Again",
    "\u53D6\u6D88": "Cancel",
    "\u786E\u8BA4\u4EE5\u4E0B\u8BC6\u522B\u7ED3\u679C\u540E\u518D\u5199\u5165\uFF1A\u53EF\u5BF9\u6BCF\u4E2A\u5DE5\u4F5C\u8868\u624B\u52A8\u5207\u6362\u5F52\u7C7B\uFF08\u8BBE\u5907\u6E05\u5355 / VLAN \u89C4\u5212 / \u7AEF\u53E3\u6620\u5C04\uFF09\uFF0C\u5E26\u5B57\u6BB5\u544A\u8B66\u7684\u884C\u5C06\u88AB\u8DF3\u8FC7\u5E76\u5728\u4E0B\u65B9\u6807\u6CE8\u3002": "Review the recognized results before writing: you can switch the category of each worksheet manually (Devices / VLANs / Ports); rows with field warnings are skipped and marked below.",
    "\u65B0\u5EFA\u69FD\u4F4D\u6587\u4EF6\u540D\uFF0C\u5982 b3_import.xlsx.json": "New slot file name, e.g. b3_import.xlsx.json",
    "\u5BFC\u5165\u5230\u65B0\u69FD\u4F4D": "Import to New Slot",
    "\u5408\u5E76\u5230\u5F53\u524D\u65B9\u6848": "Merge into Current Plan",
    "\u8BBE\u5907\u6E05\u5355": "Devices",
    "VLAN \u89C4\u5212": "VLANs",
    "\u7AEF\u53E3\u6620\u5C04": "Ports",
    "\u672A\u8BC6\u522B": "Unrecognized",
    "\u8BBE\u5907\u914D\u7F6E\u6587\u672C\u5BFC\u5165 / \u5BFC\u51FA (.cfg / .txt)": "Device Config Import / Export (.cfg / .txt)",
    "\u652F\u6301\u5BFC\u5165\u672C\u5730\u914D\u7F6E\u6587\u4EF6\u4F5C\u4E3A Diff \u57FA\u7EBF\uFF0C\u6216\u5C06\u5F53\u524D\u91C7\u96C6 / \u5F85\u4E0B\u53D1\u547D\u4EE4\u811A\u672C\u4E00\u952E\u5BFC\u51FA": "Import a local config file as Diff baseline, or export the collected device config / command script in one click",
    "\u5BFC\u5165\u8BBE\u5907\u914D\u7F6E\u6587\u672C\uFF08Diff \u57FA\u7EBF\uFF09": "Import Device Config (Diff Baseline)",
    "\u9009\u62E9\u672C\u5730\u4EA4\u6362\u673A\u914D\u7F6E\u6587\u4EF6\uFF0C\u4FDD\u5B58\u4E3A\u57FA\u7EBF\u5FEB\u7167\u5E76\u4E0E\u6700\u8FD1\u5FEB\u7167\u81EA\u52A8\u751F\u6210 Diff \u9884\u89C8\u3002": "Choose a local switch config file to save as a baseline snapshot and auto-generate a Diff preview against the latest snapshot.",
    "\u8BBE\u5907\u540D\u79F0\uFF0C\u5982 CORE-SW1": "Device name, e.g. CORE-SW1",
    "\u9009\u62E9 .cfg / .txt": "Choose .cfg / .txt",
    "\u5BFC\u51FA\u5F53\u524D\u8BBE\u5907\u914D\u7F6E / \u547D\u4EE4\u811A\u672C": "Export Current Device Config / Command Script",
    "\u5C06\u6700\u8FD1\u91C7\u96C6\u7684\u8BBE\u5907\u8FD0\u884C\u914D\u7F6E\uFF0C\u6216\u5F53\u524D\u5F85\u4E0B\u53D1 CLI \u547D\u4EE4\u811A\u672C\u5BFC\u51FA\u4E3A .cfg / .txt\uFF08\u6587\u4EF6\u540D\u81EA\u52A8\u5E26\u8BBE\u5907\u540D\u4E0E\u65F6\u95F4\u6233\uFF09\u3002": "Export the latest collected running config or the current CLI command script as .cfg / .txt (file name includes device name and timestamp).",
    "\u8BBE\u5907\u540D\uFF08\u53EF\u9009\uFF09": "Device name (optional)",
    "\u5BFC\u51FA\u5F53\u524D\u91C7\u96C6\u914D\u7F6E": "Export Collected Config",
    "\u5BFC\u51FA\u547D\u4EE4\u811A\u672C": "Export Command Script",
    "\u4E2A\u4EBA\u8BBE\u7F6E\u8131\u654F\u8FC1\u79FB (JSON)": "Portable Settings Migration (JSON)",
    "\u5BFC\u51FA\u754C\u9762\u8BED\u8A00\u3001\u4E3B\u9898\u3001AI Base URL / \u6A21\u578B\u540D\u4E0E\u5E38\u7528\u504F\u597D\uFF1B\u7EDD\u4E0D\u5305\u542B\u771F\u5B9E API Key\u3001SSH \u5BC6\u7801\u6216\u79C1\u94A5": "Export UI language, theme, AI Base URL / model name and preferences; never includes real API keys, SSH passwords or private keys",
    "\u5BFC\u51FA\u4FBF\u643A\u8BBE\u7F6E": "Export Portable Settings",
    "\u5BFC\u51FA\u4FBF\u643A\u8BBE\u7F6E (.json)": "Export Portable Settings (.json)",
    "\u5BFC\u51FA\u6587\u4EF6\u81EA\u52A8\u7F6E\u7A7A / \u7701\u7565\u6240\u6709\u5BC6\u94A5\u5B57\u6BB5\uFF1B\u5BFC\u5165\u5230\u65B0\u73AF\u5883\u540E\u8BF7\u624B\u52A8\u8865\u586B API Key\u3002": "Exported files omit all key fields; enter your API key manually in the new environment.",
    "\u5BFC\u5165\u4FBF\u643A\u8BBE\u7F6E": "Import Portable Settings",
    "\u5BFC\u5165\u4FBF\u643A\u8BBE\u7F6E (JSON)": "Import Portable Settings (JSON)",
    "\u9009\u62E9\u4FBF\u643A\u8BBE\u7F6E .json": "Choose Portable Settings .json",
    "\u5BFC\u5165\u65F6\u82E5\u6587\u4EF6\u4E2D\u7684\u5BC6\u94A5\u5B57\u6BB5\u4E3A\u7A7A\uFF0C\u5C06\u4FDD\u7559\u672C\u5730\u5DF2\u6709\u5BC6\u94A5\uFF0C\u4E0D\u4F1A\u8BEF\u8986\u76D6\u3002": "If a key field in the imported file is empty, existing local keys are kept and never overwritten.",
    "\u6587\u4EF6\u7EA7\u63D0\u793A\uFF1A": "File-level warning: ",
    "\u5B57\u6BB5\u544A\u8B66\uFF1A": "Field warnings: ",
    "\u5F52\u7C7B\uFF1A": "Category: ",
    "\u8BE5\u5DE5\u4F5C\u8868\u6682\u65E0\u53EF\u7528\u8BB0\u5F55\uFF0C\u8BF7\u624B\u52A8\u9009\u62E9\u5F52\u7C7B\u540E\u91CD\u65B0\u89E3\u6790\u3002": "No usable records in this worksheet; pick a category to re-parse.",
    "\u6B63\u5728\u89E3\u6790\u8868\u683C\u4E0E\u8BC6\u522B\u7F16\u7801...": "Parsing sheets and detecting encoding...",
    "\u8BC6\u522B\u7ED3\u679C\u4E3A\u7A7A\uFF0C\u6682\u65E0\u53EF\u5BFC\u5165\u7684\u8BB0\u5F55\uFF08\u8BF7\u68C0\u67E5\u5F52\u7C7B\u6216\u8868\u5934\uFF09": "No records to import (check category or headers)",
    "\u8BF7\u5148\u9009\u62E9\u5E76\u89E3\u6790\u5BFC\u5165\u6587\u4EF6": "Select and parse import files first",
    "\u8BF7\u5148\u6253\u5F00\u4E00\u4E2A\u65B9\u6848\u69FD\u4F4D": "Open a plan slot first",
    "\u5408\u5E76\u4FDD\u5B58\u5931\u8D25": "Failed to merge and save",
    "\u5BFC\u5165\u5230\u65B0\u69FD\u4F4D\u5931\u8D25": "Failed to import into new slot",
    "\u5F53\u524D\u547D\u4EE4\u6E05\u5355\u4E3A\u7A7A\uFF0C\u65E0\u6CD5\u5BFC\u51FA": "Command list is empty; nothing to export",
    "\u5C1A\u672A\u91C7\u96C6\u5230\u8BBE\u5907\u8FD0\u884C\u914D\u7F6E\uFF0C\u8BF7\u5148\u5728\u300C\u8FDE\u63A5\u4E0E\u6478\u5E95\u300D\u6267\u884C\u53EA\u8BFB\u6478\u5E95\uFF0C\u6216\u5148\u5B8C\u6210\u4E00\u6B21\u9884\u6F14/\u4E0B\u53D1": "No running config collected yet; run a read-only discovery first or complete a dry run/apply",
    "\u8BFB\u53D6\u6587\u4EF6\u5931\u8D25": "Failed to read file",
    "\u5BFC\u5165\u5931\u8D25": "Import failed",
    "\u5BFC\u51FA\u5931\u8D25": "Export failed",
    "\u5DF2\u5BFC\u51FA": "Exported",
    "\u57FA\u7EBF\u5DF2\u4FDD\u5B58": "Baseline saved",
    "\u4E0B\u8F7D": "Download",
    "\u5DF2\u4E0B\u8F7D\u6807\u51C6\u5BFC\u5165\u6A21\u677F": "Standard import template downloaded",
    "\u8868\u683C\u5BFC\u5165\u65B9\u6848": "Table Import Plan",
    "\u89E3\u6790\u5BFC\u5165\u6587\u4EF6\u5931\u8D25": "Failed to parse import files",
    "\u8BF7\u9009\u62E9 .xlsx \u6216 .csv \u6587\u4EF6": "Please select .xlsx or .csv files",
    "\u751F\u6210\u5BFC\u5165\u6A21\u677F\u5931\u8D25": "Failed to generate import template",
    "\u5BFC\u5165\u8BBE\u5907\u914D\u7F6E\u5931\u8D25": "Failed to import device config",
    "\u547D\u4EE4\u811A\u672C": "Command Script",
    "\u91C7\u96C6\u914D\u7F6E": "Collected Config",
    "\u5C1A\u672A\u91C7\u96C6\u6216\u586B\u5199\u53EF\u5BFC\u51FA\u7684\u8BBE\u5907\u914D\u7F6E\uFF0C\u8BF7\u5148\u6267\u884C\u53EA\u8BFB\u6478\u5E95": "No device config available to export; run a read-only discovery first",
    "\u5BFC\u51FA\u8BBE\u5907\u914D\u7F6E\u5931\u8D25": "Failed to export device config",
    "\u5BFC\u51FA\u4FBF\u643A\u8BBE\u7F6E\u5931\u8D25": "Failed to export portable settings",
    "\u5BFC\u5165\u4FBF\u643A\u8BBE\u7F6E\u5931\u8D25": "Failed to import portable settings"
  };
  var I18N_PATTERNS = [
    [["\u547D\u4EE4 '", "' \u547D\u4E2D[", "]\u4FE1\u53F7\uFF1A", "\uFF08", "\uFF09"], ["Command '", "' matched [", "] signal: ", " (", ")"]],
    [["", " \xB7 ", " \u53F0\u8BBE\u5907 \xB7 ", " \u4E2A VLAN"], ["", " \xB7 ", " devices \xB7 ", " VLANs"]],
    [["\u547D\u4EE4: ", " (\u7B2C ", " \u884C) \u2192 ", ""], ["Command: ", " (line ", ") \u2192 ", ""]],
    [["[", "] \u7B2C ", " \u884C\uFF1A", ""], ["[", "] Line ", ": ", ""]],
    [["+", " \u65B0\u589E / -", " \u79FB\u9664 / ", " \u672A\u53D8"], ["+", " added / -", " removed / ", " unchanged"]],
    [["\u547D\u4E2D\u5199\u64CD\u4F5C/\u5371\u9669\u8BCD\u5143 '", "'\uFF08\u8BCD\u5143 '", "'\uFF0C\u547D\u4EE4 '", "'\uFF09\uFF0C\u5DF2\u7531\u53EA\u8BFB\u62A4\u680F\u786C\u62E6\u622A"], ["Write/dangerous token '", "' matched (token '", "', command '", "'), hard-blocked by the read-only guard"]],
    [["\u5DF2\u5339\u914D\u89C6\u56FE\u89C4\u5219 '", "'\uFF08", "\uFF09\uFF1A", ""], ["Matched view rule '", "' (", "): ", ""]],
    [["\u5DF2\u751F\u6548 ", " \u9879 \xB7 \u5EFA\u8BAE\u52A8\u4F5C ", " \u9879"], ["", " effective \xB7 ", " suggested actions"]],
    [["\u53EA\u8BFB\u63A2\u6D4B\u56DE\u663E\u660E\u7EC6\uFF08\u5171 ", " \u6B65", "\uFF09"], ["Read-only probe output (", " steps", ")"]],
    [["[\u751F\u6548\u89C4\u5219\u63D0\u9192 \xB7 ", "] ", ""], ["[Activation rule reminder \xB7 ", "] ", ""]],
    [["", " \xB7 ", "\uFF08\u56DE\u8F66\u590D\u5236\uFF09"], ["", " \xB7 ", " (Enter to copy)"]],
    [["\u4E32\u53E3 \xB7 ", " @ ", ""], ["Serial \xB7 ", " @ ", ""]],
    [["\u5DF2\u590D\u5236 ", " \u547D\u4EE4\uFF1A", ""], ["Copied ", " command: ", ""]],
    [["\u5DF2\u5339\u914D\u89C6\u56FE\u89C4\u5219 '", "'\uFF08", "\uFF09\uFF0C\u4ECD\u9700\u8865\u5168\u751F\u6548\u52A8\u4F5C"], ["Matched view rule '", "' (", "); activation actions are still missing"]],
    [["\u672A\u751F\u6548: ", "\uFF08", "\uFF09"], ["Not effective: ", " (", ")"]],
    [["\u5DF2\u4E0B\u53D1\u542F\u7528\u547D\u4EE4 ", " \u4F46 after.cfg \u63A5\u53E3 ", " \u4ECD\u4E3A shutdown \u72B6\u6001"], ["Activation command ", " was sent, but interface ", " is still shutdown in after.cfg"]],
    [["\u63A5\u53E3 ", " \u5728 after.cfg \u4E2D\u4ECD\u4E3A shutdown \u72B6\u6001\uFF0C\u7F3A\u5C11\u542F\u7528\u547D\u4EE4 ", ""], ["Interface ", " is still shutdown in after.cfg; missing activation command ", ""]],
    [["\u547D\u4EE4 '", "' \u6267\u884C\u5931\u8D25: ", ""], ["Command '", "' failed: ", ""]],
    [["\u81EA\u52A8\u6FC0\u6D3B\u547D\u4EE4 '", "' \u6267\u884C\u5931\u8D25: ", ""], ["Auto activation command '", "' failed: ", ""]],
    [["\u53EA\u8BFB\u62A4\u680F\u62E6\u622A\u989D\u5916\u63A2\u6D4B\u547D\u4EE4 '", "': ", ""], ["Read-only guard blocked extra probe command '", "': ", ""]],
    [["\u53EA\u8BFB\u62A4\u680F\u62E6\u622A\u63A2\u6D4B\u547D\u4EE4 '", "': ", ""], ["Read-only guard blocked probe command '", "': ", ""]],
    [["\u63A2\u6D4B\u547D\u4EE4 '", "' \u6267\u884C\u5931\u8D25: ", ""], ["Probe command '", "' failed: ", ""]],
    [["\u53EA\u8BFB\u62A4\u680F\u62E6\u622A\u4F53\u68C0\u547D\u4EE4 '", "': ", ""], ["Read-only guard blocked health check command '", "': ", ""]],
    [["\u4F53\u68C0\u547D\u4EE4 '", "' \u6267\u884C\u5931\u8D25: ", ""], ["Health check command '", "' failed: ", ""]],
    [["\u53EA\u8BFB\u62A4\u680F\u62E6\u622A\u5173\u95ED\u5206\u9875\u547D\u4EE4 '", "': ", ""], ["Read-only guard blocked disable-paging command '", "': ", ""]],
    [["\u53D1\u73B0\u65B0\u7248\u672C ", "\uFF0C\u5F53\u524D\u7248\u672C ", ""], ["New version ", " available; current version ", ""]],
    [["", " \u53F0\u8BBE\u5907 / ", " VLAN"], ["", " devices / ", " VLAN"]],
    [["\u89C4\u5212\u65B9\u6848\uFF1A", " \u53F0\u8BBE\u5907 / ", " VLAN"], ["", " devices / ", " VLAN"]],
    [["\u7B2C ", " \u9879 VLAN id (", ") \u8D85\u51FA 1~4094 \u8303\u56F4"], ["VLAN item ", ": id (", ") is outside 1-4094"]],
    [["AI \u670D\u52A1\u8FD4\u56DE HTTP ", ": ", ""], ["AI service returned HTTP ", ": ", ""]],
    [["\u5DF2\u5B8C\u6210 ", " \u6B65\u53EA\u8BFB\u67E5\u8BE2\uFF0C\u4F46\u6C47\u603B\u8BCA\u65AD\u5931\u8D25\uFF1A", ""], ["Completed ", " read-only query steps, but diagnosis summary failed: ", ""]],
    [["\u5199\u5165\u4EA4\u4ED8\u5305 ", " \u5931\u8D25: ", ""], ["Failed to write handover package ", ": ", ""]],
    [["\u9632\u5931\u8054\u7EA2\u7EBF\u9884\u5BA1\u68C0\u51FA ", " \u9879\u9AD8\u5371\u5931\u8054\u98CE\u9669\uFF01\n\u5F3A\u70C8\u5EFA\u8BAE\u5148\u6309\u63D0\u793A\u4FEE\u6B63\u547D\u4EE4\u3002\u786E\u5B9A\u4ECD\u8981\u7EE7\u7EED\u4E0B\u53D1\u5417\uFF1F"], ["Preflight detected ", " high-risk disconnect findings!\nFix the commands as suggested first. Continue applying anyway?"]],
    [["\u672A\u53D1\u73B0\u8986\u76D6 Trunk \u539F VLAN\u3001\u8BEF\u5173\u7BA1\u7406\u53E3/VLAN ", " \u6216\u5220\u9ED8\u8BA4\u8DEF\u7531\u98CE\u9669\u3002"], ["No risk of overwriting Trunk VLANs, shutting down the management port/VLAN ", " or deleting the default route."]],
    [["\u5DF2\u4ECE", "\u5E26\u5165\u4E0B\u53D1\u533A\u5E76\u5B8C\u6210\u9632\u5931\u8054\u9884\u5BA1\uFF0C\u8BF7\u4EBA\u5DE5\u6838\u5BF9\u540E\u518D\u51B3\u5B9A\u662F\u5426\u4E0B\u53D1"], ["Carried from ", " into Safe Apply with preflight completed; review manually before applying"]],
    [["\u5DF2\u5C06\u8BBE\u5907 ", " \u7684\u57FA\u7840\u89C4\u5212\u547D\u4EE4\u8F7D\u5165\u5B89\u5168\u4E0B\u53D1\u5DE5\u4F5C\u53F0"], ["Loaded basic plan commands for device ", " into the Safe Apply workbench"]],
    [["\u5DF2\u586B\u5165\u300C", "\u300D\u9884\u8BBE\uFF0C\u8BF7\u6309\u9700\u586B\u5199 API Key"], ['Filled preset "', '"; enter your API Key as needed']],
    [["\u67E5\u770B\u5168\u90E8\u4E0B\u53D1\u6267\u884C\u65E5\u5FD7\uFF08\u5171 ", " \u6761\uFF09"], ["View full apply log (", " entries)"]],
    [["\u786E\u5B9A\u5220\u9664\u5DF2\u4FDD\u5B58\u7684\u6A21\u578B\u914D\u7F6E\u300C", "\u300D\uFF1F"], ['Delete saved model profile "', '"?']],
    [["\u5F52\u4E00\u5316\u5B9A\u4F4D\u7ED3\u679C\uFF08\u547D\u4E2D ", " \u884C\uFF09"], ["normalized lookup result (", " hits)"]],
    [["\u5DF2\u5C06\u300C", "\u300D\u5E26\u5165\u53EA\u8BFB\u68C0\u67E5\u8F93\u5165\u6846"], ['Carried "', '" into the read-only check input']],
    [["", " \u2014 A4 \u7AE3\u5DE5\u9A8C\u6536\u5355\u9884\u89C8"], ["", " \u2014 A4 Acceptance Report Preview"]],
    [["\u76EE\u6807\u54C1\u724C CLI \u8349\u6848\uFF08", "\uFF09"], ["Target vendor CLI draft (", ")"]],
    [["\u5DF2\u5207\u6362\u5F53\u524D\u6FC0\u6D3B\u6A21\u578B\u4E3A\uFF1A", ""], ["Active model switched to: ", ""]],
    [["\u53EA\u8BFB\u5DF2\u6267\u884C \xB7 ", " ms"], ["Read-only executed \xB7 ", " ms"]],
    [["\u5DF2\u62E6\u622A ", " \u6761\u975E\u53EA\u8BFB\u63D0\u8BAE"], ["Blocked ", " non-read-only suggestions"]],
    [["\u786E\u5B9A\u5220\u9664\u65B9\u6848\u69FD\u4F4D ", " \uFF1F"], ["Delete plan slot ", " ?"]],
    [["\u68C0\u51FA ", " \u9879\u914D\u7F6E\u672A\u751F\u6548"], ["", " config items not effective"]],
    [["\u5DF2\u8FFD\u52A0\u5EFA\u8BAE\u751F\u6548\u547D\u4EE4\uFF1A", ""], ["Appended suggested activation command: ", ""]],
    [["\u8FDE\u63A5\u6210\u529F \xB7 ", " ms"], ["Connected \xB7 ", " ms"]],
    [["\u6392\u67E5\u8F68\u8FF9\uFF08\u5171 ", " \u6B65\uFF09"], ["Troubleshooting trail (", " steps)"]],
    [["\u5DF2\u5728\u7CFB\u7EDF\u6D4F\u89C8\u5668\u6253\u5F00 ", ""], ["Opened in system browser: ", ""]],
    [["\u5DF2\u6DFB\u52A0\u5230\u5F53\u524D\u5382\u5546\uFF1A", ""], ["Added to current vendor: ", ""]],
    [["\u5305\u542B ", " \u4E2A\u5F52\u6863\u6587\u4EF6"], ["Contains ", " archive files"]],
    [["\u7532\u65B9\u4EA4\u4ED8\u5305\u5DF2\u751F\u6210\uFF1A", ""], ["Client handover package generated: ", ""]],
    [["\u8131\u654F\u8BCA\u65AD\u5305\u5DF2\u751F\u6210\uFF1A", ""], ["Sanitized diagnostic package generated: ", ""]],
    [["\u81EA\u5B9A\u4E49\u52A0\u901F\u524D\u7F00\uFF08", "\uFF09"], ["Custom mirror prefix (", ")"]],
    [["\u5DF2\u4FDD\u5B58\u5BC6\u94A5 (", ")"], ["Saved key (", ")"]],
    [["\u5DF2\u4FDD\u5B58\u5E76\u542F\u7528\u300C", "\u300D"], ['Saved and activated "', '"']],
    [["\u5DF2\u5220\u9664\u6A21\u578B\u914D\u7F6E ", ""], ["Deleted model profile ", ""]],
    [["\u5DF2\u590D\u5236\u4FDD\u5B58\u547D\u4EE4\uFF1A", ""], ["Copied save command: ", ""]],
    [["\u5DF2\u5BFC\u5165\u65B9\u6848\u69FD\u4F4D ", ""], ["Imported plan slot ", ""]],
    [["\u79BB\u7EBF\u6F14\u793A \xB7 ", ""], ["Offline demo \xB7 ", ""]],
    [["\u6B63\u5728\u6267\u884C", "..."], ["Running ", "..."]],
    [["\u5F53\u524D\u6FC0\u6D3B\u6A21\u578B\uFF1A", ""], ["Active model: ", ""]],
    [["", " \u4E2A VLAN"], ["", " VLANs"]],
    [["", " \xB7 \u4FDD\u5B58\u914D\u7F6E"], ["", " \xB7 Save Config"]],
    [["\u5DF2\u521B\u5EFA\u5E76\u6253\u5F00 ", ""], ["Created and opened ", ""]],
    [["\u5DF2\u590D\u5236\u547D\u4EE4\uFF1A", ""], ["Copied command: ", ""]],
    [["\u5DF2\u66F4\u65B0 \xB7 ", ""], ["Updated \xB7 ", ""]],
    [["\u7AEF\u53E3/\u4E0A\u8054\uFF1A", ""], ["Ports/uplinks: ", ""]],
    [["\u5F53\u524D\u7248\u672C\uFF1Av", ""], ["Current version: v", ""]],
    [["\u5DF2\u4FDD\u5B58\u65B9\u6848 ", ""], ["Saved plan ", ""]],
    [["\u7B2C ", " \u884C\uFF1A"], ["Line ", ": "]],
    [["\u53EA\u8BFB\u6267\u884C\uFF1A", ""], ["Read-only run: ", ""]],
    [["\u547D\u4E2D\u547D\u4EE4\uFF1A", ""], ["Matched command: ", ""]],
    [["\u5B89\u5168\u5EFA\u8BAE\uFF1A", ""], ["Safety suggestion: ", ""]],
    [["\u98CE\u9669\u8BF4\u660E\uFF1A", ""], ["Risk details: ", ""]],
    [["\u89C4\u5212\u8349\u6848\uFF1A", ""], ["Draft plan: ", ""]],
    [["\u62E6\u622A\u539F\u56E0\uFF1A", ""], ["Block reason: ", ""]],
    [["\u6700\u7EC8\u8BCA\u65AD\uFF1A", ""], ["Final diagnosis: ", ""]],
    [["\u53EF\u80FD\u6839\u56E0\uFF1A", ""], ["Possible causes: ", ""]],
    [["\u540E\u7EED\u5EFA\u8BAE\uFF1A", ""], ["Next steps: ", ""]],
    [["\u8BCA\u65AD\u7ED3\u8BBA\uFF1A", ""], ["Diagnosis: ", ""]],
    [["\u8FC1\u79FB\u8BF4\u660E\uFF1A", ""], ["Migration notes: ", ""]],
    [["\u5F53\u524D\u7B56\u7565\uFF1A", ""], ["Current policy: ", ""]],
    [["", " \u53F0\u8BBE\u5907"], ["", " devices"]],
    [["", " \u6761\u94FE\u8DEF"], ["", " links"]],
    [["\u5DF2\u5220\u9664 ", ""], ["Deleted ", ""]],
    [["\u56DE\u590D\uFF1A", ""], ["Reply: ", ""]],
    [["\u6B65\u9AA4 ", ""], ["Step ", ""]],
    [["\u76EE\u7684\uFF1A", ""], ["Purpose: ", ""]],
    [["\u7B2C ", " \u6B65"], ["Step ", ""]],
    [["\u7B2C ", " \u884C"], ["Line ", ""]],
    [["\uFF08\u5171 ", " \u6B65\uFF09"], ["(", " steps)"]],
    [["\uFF08\u5171 ", " \u6761\uFF09"], ["(", " entries)"]],
    [["[\u672A\u751F\u6548\u544A\u8B66] ", ""], ["[Not effective] ", ""]],
    [["\u8BBE\u5907\u7EA7 ", " \u52A8\u4F5C\u5F85\u8865\u53D1"], ["Device-level ", " action pending"]],
    [["\u6700\u7EC8\u63D0\u793A\u7B26 ", " \u4ECD\u542B\u672A\u63D0\u4EA4\u6807\u8BB0 [*...]\uFF0C\u914D\u7F6E\u53EF\u80FD\u672A\u63D0\u4EA4\u751F\u6548"], ["Final prompt ", " still shows an uncommitted marker [*...]; the configuration may not be committed yet"]],
    [["\u672A\u627E\u5230\u54C1\u724C\u65B9\u8A00: ", ""], ["Vendor dialect not found: ", ""]],
    [["\u5F53\u524D\u5DF2\u662F\u6700\u65B0\u7248\u672C\uFF08", "\uFF09"], ["Already up to date (", ")"]],
    [["\u5171 ", " \u6761"], ["", " entries"]],
    [["\u5171 ", " \u6B65"], ["", " steps"]],
    [["\u672A\u627E\u5230\u6307\u5B9A AI \u914D\u7F6E: ", ""], ["AI profile not found: ", ""]],
    [["\u672A\u627E\u5230\u8981\u5220\u9664\u7684 AI \u914D\u7F6E: ", ""], ["AI profile to delete not found: ", ""]],
    [["\u4E0D\u652F\u6301\u7684 action: ", ""], ["Unsupported action: ", ""]],
    [["\u7B2C ", " \u9879 VLAN \u7F3A\u5C11\u5408\u6CD5\u6570\u5B57 id"], ["VLAN item ", ": missing valid numeric id"]],
    [["\u89C4\u5212\u65B9\u6848\uFF1A", ""], ["Plan: ", ""]],
    [["\u5F53\u524D\u7CFB\u7EDF\u672A\u68C0\u6D4B\u5230 WebView2 Runtime\uFF0C\u5DF2\u81EA\u52A8\u5207\u6362\u4E3A\u7EAF\u6D4F\u89C8\u5668\u517C\u5BB9\u6A21\u5F0F\uFF08", "\uFF09\uFF0C\u5168\u90E8\u529F\u80FD\u53EF\u6B63\u5E38\u4F7F\u7528\u3002"], ["WebView2 Runtime was not detected; switched to pure-browser compatibility mode (", "). All features work normally."]],
    [["\u6293\u53D6\u6539\u524D\u8FD0\u884C\u914D\u7F6E before.cfg \u5931\u8D25: ", ""], ["Failed to fetch before running config before.cfg: ", ""]],
    [["\u6293\u53D6\u6539\u540E\u8FD0\u884C\u914D\u7F6E after.cfg \u5931\u8D25: ", ""], ["Failed to fetch after running config after.cfg: ", ""]],
    [["\u68C0\u6D4B\u5230\u547D\u4EE4\u62FC\u63A5\u6216\u6362\u884C\u6CE8\u5165\u5B57\u7B26 '", "'\uFF0C\u5DF2\u786C\u62E6\u622A"], ["Command chaining/newline injection character '", "' detected and hard-blocked"]],
    [["\u547D\u4EE4 '", "' \u65E0\u6CD5\u89E3\u6790\u51FA\u6709\u6548\u8BCD\u5143\uFF0C\u5DF2\u62E6\u622A"], ["Command '", "' has no valid tokens and was blocked"]],
    [["\u547D\u4EE4 '", "' \u4E0D\u5728\u53EA\u8BFB\u767D\u540D\u5355\u5185\uFF08\u4EC5\u5141\u8BB8 ? / help / display / show / \u4E34\u65F6\u5173\u5206\u9875\u547D\u4EE4\uFF09"], ["Command '", "' is not in the read-only allowlist (only ? / help / display / show / temporary paging-off commands)"]],
    [["\u4E0D\u652F\u6301\u7684\u4F53\u68C0\u5206\u7C7B: ", ""], ["Unsupported health check category: ", ""]],
    [["\u56DE\u663E\u547D\u4E2D\u901A\u7528\u544A\u8B66/\u672A\u751F\u6548\u5173\u952E\u8BCD '", "'"], ["Output matched generic warning/not-effective keyword '", "'"]],
    [["\u4E0D\u652F\u6301\u7684\u4F20\u8F93\u5C42\u7C7B\u578B: ", ""], ["Unsupported transport type: ", ""]],
    [["\u4E32\u53E3\u63A2\u6D4B\u4EFB\u52A1\u5931\u8D25: ", ""], ["Serial probe task failed: ", ""]],
    [["\u5E8F\u5217\u5316\u63A2\u6D4B\u7ED3\u679C\u5931\u8D25: ", ""], ["Failed to serialize probe result: ", ""]],
    [["\u5E8F\u5217\u5316\u4E0B\u53D1\u62A5\u544A\u5931\u8D25: ", ""], ["Failed to serialize apply report: ", ""]],
    [["\u5E8F\u5217\u5316\u4F53\u68C0\u62A5\u544A\u5931\u8D25: ", ""], ["Failed to serialize health check report: ", ""]],
    [["\u5E8F\u5217\u5316 Diff \u7ED3\u679C\u5931\u8D25: ", ""], ["Failed to serialize Diff result: ", ""]],
    [["\u5E8F\u5217\u5316\u9884\u68C0\u7ED3\u679C\u5931\u8D25: ", ""], ["Failed to serialize preflight result: ", ""]],
    [["\u8BFB\u53D6\u4E0B\u8F7D\u6587\u4EF6\u5931\u8D25: ", ""], ["Failed to read download file: ", ""]],
    [["\u521B\u5EFA\u914D\u7F6E\u76EE\u5F55\u5931\u8D25: ", ""], ["Failed to create config directory: ", ""]],
    [["\u5E8F\u5217\u5316 AI \u914D\u7F6E\u5931\u8D25: ", ""], ["Failed to serialize AI config: ", ""]],
    [["\u5199\u5165 config.toml \u5931\u8D25: ", ""], ["Failed to write config.toml: ", ""]],
    [["\u521D\u59CB\u5316 HTTP \u5BA2\u6237\u7AEF\u5931\u8D25: ", ""], ["Failed to initialize HTTP client: ", ""]],
    [["\u8BF7\u6C42 AI \u670D\u52A1\u5931\u8D25: ", ""], ["AI service request failed: ", ""]],
    [["\u65E0\u6CD5\u89E3\u6790 AI \u54CD\u5E94\u5185\u5BB9: ", ""], ["Failed to parse AI response content: ", ""]],
    [["\u89C4\u5212 JSON \u7ED3\u6784\u6821\u9A8C\u672A\u901A\u8FC7: ", ""], ["Plan JSON schema validation failed: ", ""]],
    [["\u5DF2\u5B8C\u6210 ", " \u6B65\u53EA\u8BFB\u6392\u67E5\u3002"], ["Completed ", " read-only troubleshooting steps."]],
    [["\u547D\u4EE4\u6267\u884C\u5931\u8D25: ", ""], ["Command execution failed: ", ""]],
    [["\u8BFB\u53D6\u9879\u76EE\u89C4\u5212\u5931\u8D25: ", ""], ["Failed to read project plan: ", ""]],
    [["\u521B\u5EFA\u4EA4\u4ED8\u5305\u8F93\u51FA\u76EE\u5F55\u5931\u8D25: ", ""], ["Failed to create handover output directory: ", ""]],
    [["\u5E8F\u5217\u5316\u89C4\u5212\u5931\u8D25: ", ""], ["Failed to serialize plan: ", ""]],
    [["\u62C9\u8D77\u7CFB\u7EDF\u6D4F\u89C8\u5668\u5931\u8D25: ", ""], ["Failed to launch system browser: ", ""]],
    [["\u53D1\u73B0\u65B0\u7248\u672C ", ""], ["New version available: ", ""]],
    [["\uFF08\u5F53\u524D/\u5386\u53F2\u63D0\u793A\u7B26\u547D\u4E2D when_prompt_regex\uFF09"], [" (current/history prompt matched when_prompt_regex)"]],
    [["\u5F53\u524D/\u5386\u53F2\u63D0\u793A\u7B26\u547D\u4E2D when_prompt_regex"], ["current/history prompt matched when_prompt_regex"]],
    [["\u8BC6\u522B\u5230 ", " \u4E2A\u5DE5\u4F5C\u8868 / ", " \u6761\u8BB0\u5F55"], ["Recognized ", " sheets / ", " records"]],
    [["", " \u6761\u8BB0\u5F55"], ["", " records"]],
    [["\u5DF2\u5BFC\u51FA ", ""], ["Exported ", ""]],
    [["\u5DF2\u5BFC\u5165\u5230\u65B0\u69FD\u4F4D ", "\uFF08", " \u53F0\u8BBE\u5907 / ", " \u4E2A VLAN\uFF09"], ["Imported to new slot ", " (", " devices / ", " VLANs)"]],
    [["\u5DF2\u5408\u5E76\u5230\u5F53\u524D\u65B9\u6848\uFF1A\u65B0\u589E ", " \u53F0\u8BBE\u5907 / ", " \u4E2A VLAN"], ["Merged into current plan: added ", " devices / ", " VLANs"]],
    [["\u5DF2\u5BFC\u5165\u8BBE\u5907\u914D\u7F6E\u57FA\u7EBF ", ""], ["Imported device config baseline ", ""]],
    [["\u5DF2\u5BFC\u51FA\u8131\u654F\u4FBF\u643A\u8BBE\u7F6E ", ""], ["Exported sanitized portable settings ", ""]],
    [["", " \xB7 ", " \u4E2A\u6A21\u578B\u914D\u7F6E \xB7 \u5DF2\u8131\u654F"], ["", " \xB7 ", " model profiles \xB7 sanitized"]]
  ];

  // i18n.ts
  var I18N_SKIP_TAGS = /* @__PURE__ */ new Set(["CODE", "PRE", "SCRIPT", "STYLE", "TEXTAREA"]);
  var I18N_ATTRS = ["title", "placeholder", "aria-label"];
  var i18nTextState = /* @__PURE__ */ new WeakMap();
  var i18nAttrState = /* @__PURE__ */ new WeakMap();
  var i18nObserver = null;
  var i18nBusy = false;
  var onLanguageAppliedCb = null;
  function setOnLanguageChange(cb) {
    onLanguageAppliedCb = cb;
  }
  function detectInitialLang() {
    try {
      const saved = localStorage.getItem(I18N_LANG_KEY);
      if (saved === "zh-CN" || saved === "en") return saved;
    } catch {
    }
    const nav = String(
      navigator && navigator.languages && navigator.languages[0] || navigator && navigator.language || ""
    ).toLowerCase();
    return nav.startsWith("zh") ? "zh-CN" : "en";
  }
  state.lang = detectInitialLang();
  function isEn() {
    return state.lang === "en";
  }
  function hasCjk(str) {
    return /[\u3400-\u9fff]/.test(str);
  }
  function t(zh, en) {
    return isEn() ? en : zh;
  }
  function matchPatternEn(text) {
    if (!isEn()) return null;
    return matchPatternEnForced(text);
  }
  function matchPatternEnForced(text) {
    if (typeof text !== "string" || !hasCjk(text)) return null;
    for (const [zhSegs, enSegs] of I18N_PATTERNS) {
      if (zhSegs.length < 2 || enSegs.length !== zhSegs.length) continue;
      const first = zhSegs[0];
      const last = zhSegs[zhSegs.length - 1];
      if (first && !text.startsWith(first)) continue;
      if (last && !text.endsWith(last)) continue;
      let rest = text.slice(first.length, last ? text.length - last.length : text.length);
      if (rest.length < 0) continue;
      const parts = [];
      let ok = true;
      for (let i = 1; i < zhSegs.length - 1; i++) {
        const sep = zhSegs[i];
        const idx = rest.indexOf(sep);
        if (idx < 0) {
          ok = false;
          break;
        }
        parts.push(rest.slice(0, idx));
        rest = rest.slice(idx + sep.length);
      }
      if (!ok) continue;
      parts.push(rest);
      let out = enSegs[0];
      for (let i = 0; i < parts.length; i++) {
        out += translateCore(parts[i]) + enSegs[i + 1];
      }
      return out;
    }
    return null;
  }
  function translateText(text) {
    if (!isEn() || typeof text !== "string") return text;
    return translateTextEn(text);
  }
  function translateTextEn(text) {
    if (typeof text !== "string") return text;
    const trimmed = text.trim();
    if (!trimmed || !hasCjk(trimmed)) return text;
    if (Object.prototype.hasOwnProperty.call(I18N_EN, trimmed)) return I18N_EN[trimmed];
    const pat = matchPatternEnForced(trimmed);
    if (pat) return pat;
    return text;
  }
  function translateCore(raw) {
    if (!raw || !hasCjk(raw)) return raw;
    const lead = raw.match(/^\s*/)?.[0] ?? "";
    const tail = raw.match(/\s*$/)?.[0] ?? "";
    const core = raw.slice(lead.length, raw.length - tail.length);
    let out = core;
    if (Object.prototype.hasOwnProperty.call(I18N_EN, core)) out = I18N_EN[core];
    else {
      const pat = matchPatternEn(core);
      if (pat) out = pat;
    }
    return lead + out + tail;
  }
  function isSkippedByTag(node) {
    let p = node.parentElement;
    while (p) {
      if (I18N_SKIP_TAGS.has(p.tagName)) return true;
      p = p.parentElement;
    }
    return false;
  }
  function syncTextNode(node) {
    if (isSkippedByTag(node)) return;
    const cur = node.nodeValue;
    let st = i18nTextState.get(node);
    if (!st || cur !== st.applied) {
      st = { orig: cur, applied: cur };
      i18nTextState.set(node, st);
    }
    const want = isEn() && st.orig !== null ? translateCore(st.orig) : st.orig;
    if (cur !== want) {
      i18nBusy = true;
      try {
        node.nodeValue = want;
      } finally {
        i18nBusy = false;
      }
    }
    st.applied = want;
  }
  function syncAttr(el, attr) {
    const cur = el.getAttribute(attr);
    if (cur === null) return;
    let st = i18nAttrState.get(el);
    if (!st) {
      st = {};
      i18nAttrState.set(el, st);
    }
    let rec = st[attr];
    if (!rec || cur !== rec.applied) {
      rec = { orig: cur, applied: cur };
      st[attr] = rec;
    }
    const want = isEn() ? translateCore(rec.orig) : rec.orig;
    if (cur !== want) {
      i18nBusy = true;
      try {
        el.setAttribute(attr, want);
      } finally {
        i18nBusy = false;
      }
    }
    rec.applied = want;
  }
  function translateNode(root) {
    if (!root || i18nBusy) return;
    if (root.nodeType === 3) {
      syncTextNode(root);
      return;
    }
    if (root.nodeType !== 1 && root.nodeType !== 9 && root.nodeType !== 11) return;
    const els = [];
    if (root.nodeType === 1) els.push(root);
    if ("querySelectorAll" in root && typeof root.querySelectorAll === "function") {
      root.querySelectorAll("*").forEach((el) => els.push(el));
    }
    els.forEach((el) => {
      I18N_ATTRS.forEach((attr) => {
        if (el.hasAttribute(attr)) syncAttr(el, attr);
      });
    });
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
      acceptNode(node) {
        return isSkippedByTag(node) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT;
      }
    });
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    nodes.forEach(syncTextNode);
  }
  function startI18nObserver() {
    if (i18nObserver || !document.body || typeof MutationObserver === "undefined") return;
    i18nObserver = new MutationObserver((muts) => {
      if (!isEn() || i18nBusy) return;
      muts.forEach((m) => {
        if (m.type === "childList") {
          m.addedNodes.forEach((n) => {
            if (n.isConnected) translateNode(n);
          });
        } else if (m.type === "characterData") {
          translateNode(m.target);
        } else if (m.type === "attributes") {
          translateNode(m.target);
        }
      });
    });
    i18nObserver.observe(document.body, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
      attributeFilter: I18N_ATTRS
    });
  }
  function stopI18nObserver() {
    if (i18nObserver) {
      i18nObserver.disconnect();
      i18nObserver = null;
    }
  }
  function applyLanguage(lang, persist = true) {
    const target = lang === "en" ? "en" : "zh-CN";
    state.lang = target;
    if (persist) {
      try {
        localStorage.setItem(I18N_LANG_KEY, target);
      } catch {
      }
    }
    document.documentElement.lang = target;
    document.title = t(
      "SwitchKit v2 \u2014 \u73B0\u573A\u591A\u54C1\u724C\u4EA4\u6362\u673A\u8C03\u8BD5\u5DE5\u4F5C\u53F0",
      "SwitchKit v2 \u2014 Field Multi-Vendor Switch Debugging Workbench"
    );
    $qsa("[data-lang-pref]").forEach((btn) => {
      const active = btn.dataset.langPref === (target === "en" ? "en" : "zh");
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
    if (target === "en") startI18nObserver();
    else stopI18nObserver();
    translateNode(document.body);
    if (onLanguageAppliedCb) onLanguageAppliedCb();
  }

  // ui-utils.ts
  function errMsg(err) {
    if (err instanceof Error) return err.message;
    return String(err ?? "");
  }
  function esc(val) {
    return String(val ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }
  var toastTimer = null;
  function toast(msg, isError = false) {
    const el = document.getElementById("globalToast");
    if (!el) return;
    el.textContent = translateText(msg);
    el.className = "toast-bar " + (isError ? "toast-err" : "toast-ok");
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.add("hidden"), 5200);
  }
  var rawLogStore = /* @__PURE__ */ new Map();
  var rawLogSeq = 1;
  var LOG_HIGHLIGHT_RE = /(\b(?:err-disabled|shutdown|error|failed|fail|deny|down|err)\b)|(\b(?:warning|warn|blocking|blocked|block)\b)|(\b(?:established|passed|pass|up|ok)\b)|(\b(?:\d{1,3}\.){3}\d{1,3}\b)|(\b(?:vlanif|gigabitethernet|tengigabitethernet|fastethernet|ethernet|xge|10ge|ge|gi|fa|te|eth)\s*\d+(?:\/\d+)*(?:\.\d+)?\b)|(\bvlan\s+\d{1,4}\b)/gi;
  function formatHighlightedLog(rawText) {
    const escaped = esc(rawText);
    return escaped.replace(
      LOG_HIGHLIGHT_RE,
      (m, gErr, gWarn, gOk, gIp, gPort, gVlan) => {
        if (gErr) return `<span class="hl-err">${m}</span>`;
        if (gWarn) return `<span class="hl-warn">${m}</span>`;
        if (gOk) return `<span class="hl-ok">${m}</span>`;
        if (gIp) return `<span class="hl-ip">${m}</span>`;
        if (gPort) return `<span class="hl-port">${m}</span>`;
        if (gVlan) return `<span class="hl-vlan">${m}</span>`;
        return m;
      }
    );
  }
  function renderLogPreBlock(rawText) {
    const text = String(rawText ?? "");
    const id = `log-${rawLogSeq++}`;
    rawLogStore.set(id, text);
    if (rawLogStore.size > 300) {
      const oldest = rawLogStore.keys().next().value;
      if (oldest !== void 0) rawLogStore.delete(oldest);
    }
    const content = state.logHighlight ? formatHighlightedLog(text) : esc(text);
    const toggleLabel = state.logHighlight ? "\u7EAF\u6587\u672C" : "\u9AD8\u4EAE";
    return `
    <div class="log-block">
      <div class="log-toolbar">
        <button class="btn btn-xs" type="button" data-log-toggle="${id}">${toggleLabel}</button>
        <button class="btn btn-xs" type="button" data-log-copy="${id}">\u590D\u5236\u539F\u6587</button>
      </div>
      <pre class="cli-pre" data-log-id="${id}">${content}</pre>
    </div>
  `;
  }
  function applyLogHighlightMode(enabled) {
    state.logHighlight = !!enabled;
    try {
      localStorage.setItem("switchkit_v2_log_highlight", state.logHighlight ? "1" : "0");
    } catch {
    }
    $qsa("pre.cli-pre[data-log-id]").forEach((pre) => {
      const id = pre.dataset.logId;
      if (!id) return;
      const raw = rawLogStore.get(id);
      if (raw == null) return;
      pre.innerHTML = state.logHighlight ? formatHighlightedLog(raw) : esc(raw);
    });
    document.querySelectorAll("[data-log-toggle]").forEach((btn) => {
      btn.textContent = state.logHighlight ? "\u7EAF\u6587\u672C" : "\u9AD8\u4EAE";
    });
  }
  async function copyPlainText(text, okMsg = "\u5DF2\u590D\u5236\u7EAF\u6587\u672C\u5230\u526A\u8D34\u677F") {
    const str = String(text ?? "");
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(str);
      } else {
        const ta = document.createElement("textarea");
        ta.value = str;
        ta.style.position = "fixed";
        ta.style.opacity = "0";
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        ta.remove();
      }
      toast(okMsg);
    } catch (e) {
      toast("\u590D\u5236\u5931\u8D25\uFF1A" + errMsg(e), true);
    }
  }
  var logEventsBound = false;
  function bindLogToolbarEvents() {
    if (logEventsBound) return;
    logEventsBound = true;
    document.addEventListener("click", (e) => {
      const target = e.target;
      const toggleBtn = target?.closest?.("[data-log-toggle]");
      if (toggleBtn) {
        applyLogHighlightMode(!state.logHighlight);
        return;
      }
      const copyBtn = target?.closest?.("[data-log-copy]");
      if (copyBtn) {
        const logId = copyBtn.dataset.logCopy ?? "";
        const raw = rawLogStore.get(logId) ?? "";
        void copyPlainText(raw, "\u5DF2\u590D\u5236\u539F\u59CB\u7EAF\u6587\u672C");
      }
    });
  }

  // api.ts
  function injectLangIntoBody(options) {
    if (!options || !options.body || typeof options.body !== "string") return options ?? {};
    const method = String(options.method || "GET").toUpperCase();
    if (!["POST", "PUT", "PATCH"].includes(method)) return options;
    try {
      const obj = JSON.parse(options.body);
      if (obj && typeof obj === "object" && !Array.isArray(obj) && !("lang" in obj)) {
        return { ...options, body: JSON.stringify({ ...obj, lang: state.lang }) };
      }
    } catch {
    }
    return options;
  }
  async function api(url, options = {}) {
    const opts = injectLangIntoBody(options);
    const resp = await fetch(url, {
      headers: { "Content-Type": "application/json" },
      ...opts
    });
    const text = await resp.text();
    try {
      return JSON.parse(text);
    } catch {
      return { ok: resp.ok, error: text || `HTTP ${resp.status}` };
    }
  }

  // theme.ts
  var THEME_PREF_KEY = "switchkit_v2_theme_pref";
  var darkMedia = window.matchMedia("(prefers-color-scheme: dark)");
  function resolveEffectiveTheme(pref) {
    if (pref === "light" || pref === "dark") return pref;
    return darkMedia.matches ? "dark" : "light";
  }
  function setThemePreference(pref) {
    const validPref = pref === "light" || pref === "dark" || pref === "system" ? pref : "system";
    localStorage.setItem(THEME_PREF_KEY, validPref);
    document.documentElement.setAttribute("data-theme", resolveEffectiveTheme(validPref));
    $qsa(".seg-btn[data-theme-pref]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.themePref === validPref);
    });
  }
  var watcherBound = false;
  function initThemeWatcher() {
    if (watcherBound) return;
    watcherBound = true;
    darkMedia.addEventListener("change", () => {
      const pref = localStorage.getItem(THEME_PREF_KEY) || "system";
      if (pref === "system") {
        document.documentElement.setAttribute("data-theme", resolveEffectiveTheme("system"));
      }
    });
  }

  // snippets.ts
  var CUSTOM_SNIPPETS_KEY = "switchkit_v2_custom_snippets";
  var BUILTIN_SNIPPETS = {
    huawei_vrp: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "display interface brief" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "display transceiver verbose" },
      { label: "\u67E5 MAC / ARP", command: "display mac-address" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "display stp brief" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "display cpu-usage" }
    ],
    h3c_comware: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "display interface brief" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "display transceiver diagnosis interface" },
      { label: "\u67E5 MAC / ARP", command: "display mac-address" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "display stp brief" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "display cpu-usage" }
    ],
    cisco_ios: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "show interfaces status" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "show interfaces transceiver detail" },
      { label: "\u67E5 MAC / ARP", command: "show mac address-table" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "show spanning-tree summary" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "show processes cpu sorted" }
    ],
    ruijie_os: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "show interfaces status" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "show interfaces transceiver" },
      { label: "\u67E5 MAC / ARP", command: "show mac-address-table" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "show spanning-tree summary" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "show cpu" }
    ],
    tplink_jetstream: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "show interface status" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "show fiber-module ddm" },
      { label: "\u67E5 MAC / ARP", command: "show mac address-table" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "show spanning-tree active" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "show system-info" }
    ],
    zte_ros: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "show interface brief" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "show optical-module info" },
      { label: "\u67E5 MAC / ARP", command: "show mac" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "show spanning-tree" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "show processor" }
    ],
    maipu_os: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "show interface brief" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "show interface transceiver" },
      { label: "\u67E5 MAC / ARP", command: "show mac-address-table" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "show spanning-tree brief" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "show cpu" }
    ],
    generic_cli: [
      { label: "\u67E5\u63A5\u53E3\u72B6\u6001", command: "show interface brief" },
      { label: "\u67E5\u5149\u6A21\u5757\u529F\u7387", command: "show transceiver" },
      { label: "\u67E5 MAC / ARP", command: "show mac address-table" },
      { label: "\u67E5\u751F\u6210\u6811 / \u73AF\u8DEF", command: "show spanning-tree" },
      { label: "\u67E5 CPU / \u5185\u5B58", command: "show version" }
    ]
  };
  function loadCustomSnippets() {
    try {
      const raw = JSON.parse(localStorage.getItem(CUSTOM_SNIPPETS_KEY) || "{}");
      return raw && typeof raw === "object" && !Array.isArray(raw) ? raw : {};
    } catch {
      return {};
    }
  }
  function saveCustomSnippets(map) {
    try {
      localStorage.setItem(CUSTOM_SNIPPETS_KEY, JSON.stringify(map));
    } catch {
    }
  }
  function getSnippetsForVendor(vendorId) {
    const vid = vendorId && BUILTIN_SNIPPETS[vendorId] ? vendorId : "huawei_vrp";
    const builtins = (BUILTIN_SNIPPETS[vid] || []).map((item) => ({
      ...item,
      custom: false
    }));
    const customMap = loadCustomSnippets();
    const customs = (Array.isArray(customMap[vid]) ? customMap[vid] : []).map(
      (item, idx) => ({
        ...item,
        custom: true,
        customIdx: idx
      })
    );
    return [...builtins, ...customs];
  }
  function renderSnippetsBar(onSwitchView) {
    const grid = document.getElementById("snippetsGrid");
    const badge = document.getElementById("snippetsVendorBadge");
    if (!grid || !badge) return;
    const vendorId = $val("hcVendorSelect", "huawei_vrp") || "huawei_vrp";
    const vendorObj = state.vendors.find((v) => v.id === vendorId);
    badge.textContent = vendorObj?.name ?? vendorId;
    const list = getSnippetsForVendor(vendorId);
    grid.innerHTML = list.map(
      (item, idx) => `
      <div class="snippet-chip">
        <div class="snippet-top">
          <strong>${esc(translateText(item.label))}</strong>
          ${item.custom ? `<span class="tag tag-ok">\u81EA\u5B9A\u4E49</span>` : ""}
        </div>
        <div class="snippet-cmd">${esc(item.command)}</div>
        <div class="snippet-actions">
          <button class="btn btn-xs btn-primary" type="button" data-snip-use="${idx}">\u5E26\u5165\u53EA\u8BFB\u68C0\u67E5</button>
          <button class="btn btn-xs" type="button" data-snip-copy="${idx}">\u590D\u5236</button>
          ${item.custom ? `<button class="btn btn-xs btn-danger" type="button" data-snip-del="${item.customIdx}">\u5220\u9664</button>` : ""}
        </div>
      </div>`
    ).join("");
    $qsa("[data-snip-use]", grid).forEach((btn) => {
      btn.addEventListener("click", () => {
        const item = list[Number(btn.dataset.snipUse)];
        if (!item) return;
        $setVal("discoverExtraCmds", item.command);
        onSwitchView("connect");
        toast(`\u5DF2\u5C06\u300C${item.label}\u300D\u5E26\u5165\u53EA\u8BFB\u68C0\u67E5\u8F93\u5165\u6846`);
      });
    });
    $qsa("[data-snip-copy]", grid).forEach((btn) => {
      btn.addEventListener("click", () => {
        const item = list[Number(btn.dataset.snipCopy)];
        if (item) void copyPlainText(item.command, `\u5DF2\u590D\u5236\u547D\u4EE4\uFF1A${item.command}`);
      });
    });
    $qsa("[data-snip-del]", grid).forEach((btn) => {
      btn.addEventListener("click", () => {
        const delIdx = Number(btn.dataset.snipDel);
        const map = loadCustomSnippets();
        if (!Array.isArray(map[vendorId])) return;
        map[vendorId].splice(delIdx, 1);
        saveCustomSnippets(map);
        renderSnippetsBar(onSwitchView);
        toast("\u5DF2\u5220\u9664\u81EA\u5B9A\u4E49\u7247\u6BB5");
      });
    });
  }
  function addCustomSnippet(onSwitchView) {
    const vendorId = $val("hcVendorSelect", "huawei_vrp") || "huawei_vrp";
    const label = $val("newSnippetLabel").trim();
    const command = $val("newSnippetCmd").trim();
    if (!label || !command) {
      toast("\u8BF7\u586B\u5199\u7247\u6BB5\u540D\u79F0\u548C\u53EA\u8BFB\u547D\u4EE4", true);
      return;
    }
    const map = loadCustomSnippets();
    if (!Array.isArray(map[vendorId])) map[vendorId] = [];
    map[vendorId].push({ label, command });
    saveCustomSnippets(map);
    $setVal("newSnippetLabel", "");
    $setVal("newSnippetCmd", "");
    renderSnippetsBar(onSwitchView);
    toast(`\u5DF2\u6DFB\u52A0\u5230\u5F53\u524D\u5382\u5546\uFF1A${label}`);
  }

  // main.ts
  var renderSnippetsBar2 = () => renderSnippetsBar(switchView);
  var addCustomSnippet2 = () => addCustomSnippet(switchView);
  function rerenderForLanguage() {
    try {
      refreshConnSummaryPill();
    } catch {
    }
    try {
      const vendorSelectIds = ["hcVendorSelect", "applyVendorSelect", "diagVendorSelect", "transSourceVendor", "transTargetVendor", "aiPlanVendorSelect"];
      const savedVendors = {};
      vendorSelectIds.forEach((id) => {
        const el = $select(id);
        if (el) savedVendors[id] = el.value;
      });
      loadVendors().then(() => {
        vendorSelectIds.forEach((id) => {
          const el = $select(id);
          if (el && savedVendors[id] && [...el.options].some((o) => o.value === savedVendors[id])) el.value = savedVendors[id];
        });
      }).catch(() => {
      });
    } catch {
    }
    try {
      renderSnippetsBar2();
    } catch {
    }
    try {
      renderSlotsStrip();
    } catch {
    }
    try {
      const aiIds = ["aiIdInput", "aiNameInput", "aiProviderInput", "aiBaseUrlInput", "aiModelInput", "aiTimeoutInput", "aiKeyInput"];
      const saved = {};
      aiIds.forEach((id) => {
        const el = $field(id);
        if (el) saved[id] = el.value;
      });
      const clearEl = $input("aiClearKeyCheck");
      const allowEl = $input("aiAllowEmptyKeyCheck");
      const savedChecks = { clear: clearEl?.checked, allow: allowEl?.checked };
      renderAiSettings();
      aiIds.forEach((id) => {
        const el = $field(id);
        if (el && saved[id] !== void 0) el.value = saved[id];
      });
      if (clearEl && savedChecks.clear !== void 0) clearEl.checked = savedChecks.clear;
      if (allowEl && savedChecks.allow !== void 0) allowEl.checked = savedChecks.allow;
    } catch {
    }
    try {
      renderUpdateSettingsHint();
    } catch {
    }
    try {
      refreshHandoverReadyStatus();
    } catch {
    }
    try {
      if (state.slots && state.slots.length) syncHandoverPlanSelect();
    } catch {
    }
    if (state.lastHandoverHtml) {
      try {
        previewHandoverReport(false);
      } catch {
      }
    }
    try {
      loadHealth();
    } catch {
    }
    try {
      if (state.activePlanFile) {
        const badge = document.getElementById("activePlanBadge");
        if (badge) badge.textContent = state.activePlanIsExample ? t("\u793A\u4F8B\u4FDD\u62A4\uFF08\u53EF\u6539\u4E0D\u53EF\u5220\uFF09", "Example protected (editable, not deletable)") : t("\u53EF\u8BFB\u5199\u9879\u76EE", "Read/write project");
      }
    } catch {
    }
    if (isEn()) {
      try {
        translateNode(document.body);
      } catch {
      }
    }
  }
  function switchView(viewId) {
    $qsa(".nav-item[data-view]").forEach((b) => {
      b.classList.toggle("active", b.dataset.view === viewId);
    });
    document.querySelectorAll(".view-pane").forEach((p) => {
      p.classList.toggle("active", p.id === `view-${viewId}`);
    });
    if (viewId === "handover") {
      refreshHandoverReadyStatus();
      if (!state.lastHandoverHtml) {
        previewHandoverReport(false);
      }
    }
  }
  function buildTransportPayload() {
    if (state.transportKind === "serial") {
      const port_name = $val("serialPortSelect");
      const baud = Number($val("serialBaudSelect")) || 9600;
      const timeout_ms = Number($val("serialTimeoutInput")) || 4e3;
      const autoBaud = $checked("serialAutoBaudCheck");
      return {
        transport: "serial",
        mock: false,
        port_name,
        baud,
        bauds: autoBaud ? [9600, 115200, 38400, 57600] : [baud],
        timeout_ms
      };
    }
    if (state.transportKind === "ssh") {
      return {
        transport: "ssh",
        mock: false,
        host: $val("sshHostInput").trim(),
        port: Number($val("sshPortInput")) || 22,
        username: $val("sshUserInput").trim(),
        password: $val("sshPassInput"),
        timeout_ms: 8e3
      };
    }
    const scenario = $val("mockScenarioSelect") || "huawei_two_phase";
    return {
      transport: "mock",
      mock: true,
      mock_scenario: scenario
    };
  }
  function refreshConnSummaryPill() {
    const dot = document.getElementById("connDot");
    const txt = document.getElementById("connSummaryText");
    if (state.transportKind === "serial") {
      const p = $val("serialPortSelect") || "\u672A\u9009\u4E32\u53E3";
      const b = $val("serialBaudSelect");
      dot.className = "dot dot-live";
      txt.textContent = `\u4E32\u53E3 \xB7 ${p} @ ${b}`;
    } else if (state.transportKind === "ssh") {
      const h = $val("sshHostInput").trim() || "\u672A\u586B\u4E3B\u673A";
      dot.className = "dot dot-live";
      txt.textContent = `SSH \xB7 ${h}`;
    } else {
      const sc = $val("mockScenarioSelect");
      const scLabels = {
        huawei_two_phase: "\u534E\u4E3A\u4E24\u9636\u6BB5",
        cisco_missing_activation: "\u601D\u79D1\u672A\u751F\u6548",
        unknown_cold_switch: "\u51B7\u95E8\u5DE5\u4E1A\u673A"
      };
      dot.className = "dot dot-mock";
      txt.textContent = `\u79BB\u7EBF\u6F14\u793A \xB7 ${scLabels[sc] || sc}`;
    }
  }
  function setTransportKind(kind) {
    state.transportKind = kind;
    $qsa("#transportKindTabs .sub-tab").forEach((b) => {
      b.classList.toggle("active", b.dataset.transport === kind);
    });
    document.querySelectorAll(".transport-form").forEach((f) => {
      f.classList.toggle("active", f.id === `tf-${kind}`);
    });
    refreshConnSummaryPill();
  }
  async function loadHealth() {
    const h = await api("/api/health");
    document.getElementById("modeBadge").textContent = h.mode === "desktop" ? t("\u684C\u9762\u6A21\u5F0F", "Desktop mode") : t("\u6D4F\u89C8\u5668\u6A21\u5F0F", "Browser mode");
    document.getElementById("railVersion").textContent = h.version ? `v${h.version}` : "v2.0";
    document.getElementById("railPlansCount").textContent = String(h.plans_count ?? 0);
    document.getElementById("railVendorsCount").textContent = String(h.vendors_count ?? 0);
    document.getElementById("railDataDir").textContent = h.data_dir || "";
    const banner = document.getElementById("compatBanner");
    if (h.compat_mode || h.compat_notice) {
      banner.classList.remove("hidden");
      if (h.compat_notice) {
        document.getElementById("compatNoticeText").textContent = translateText(h.compat_notice);
      }
    } else {
      banner.classList.add("hidden");
    }
  }
  async function loadVendors() {
    const res = await api("/api/vendors");
    state.vendors = res.vendors || [];
    const optsHtml = state.vendors.map((v) => `<option value="${esc(v.id)}">${esc(translateText(v.name))} (${esc(v.id)})</option>`).join("");
    [
      "hcVendorSelect",
      "applyVendorSelect",
      "diagVendorSelect",
      "transSourceVendor",
      "transTargetVendor",
      "aiPlanVendorSelect"
    ].forEach(
      (id, idx) => {
        const el = $select(id);
        if (!el) return;
        el.innerHTML = optsHtml;
        if (idx === 3 && state.vendors.some((v) => v.id === "cisco_ios")) el.value = "cisco_ios";
        if (idx === 4 && state.vendors.some((v) => v.id === "huawei_vrp")) el.value = "huawei_vrp";
        if (idx === 5 && state.vendors.some((v) => v.id === "huawei_vrp")) el.value = "huawei_vrp";
      }
    );
    renderSnippetsBar2();
    const grid = document.getElementById("vendorsCardsGrid");
    grid.innerHTML = state.vendors.map((v) => {
      const ap = v.activation_policy || {};
      const acts = (ap.device_actions || []).map((a) => `<code>${esc(a.command)}</code>`).join(" ");
      const rules = (ap.view_rules || []).map((r) => `${esc(r.scope)}\u2192${(r.required_actions || []).map((c) => `<code>${esc(c)}</code>`).join("/")}`).join("\uFF1B");
      return `
        <div class="vendor-item">
          <div class="slot-top">
            <span>${esc(translateText(v.name))}</span>
            <span class="tag ${ap.two_phase_commit ? "tag-warn" : "tag-ok"}">${ap.two_phase_commit ? t("\u4E24\u9636\u6BB5\u63D0\u4EA4", "Two-phase commit") : t("\u5E38\u89C4\u751F\u6548", "Standard activation")}</span>
          </div>
          <div class="muted mono">${esc(v.id)} \xB7 baud=${esc(v.default_baud)} \xB7 family=${esc(v.cli_family)}</div>
          <div class="mt-6">${esc(ap.summary || "")}</div>
          <div class="mt-6"><strong>\u8BBE\u5907\u52A8\u4F5C\uFF1A</strong>${acts || "-"}</div>
          <div><strong>\u89C6\u56FE\u89C4\u5219\uFF1A</strong>${rules || "-"}</div>
        </div>
      `;
    }).join("");
  }
  function renderSlotsStrip() {
    const grid = document.getElementById("slotsGrid");
    if (!state.slots.length) {
      grid.innerHTML = `<div class="empty-box">\u6682\u65E0\u89C4\u5212\u69FD\u4F4D\uFF0C\u8BF7\u70B9\u51FB\u53F3\u4E0A\u89D2\u65B0\u5EFA\u6216\u62D6\u5165 .json \u89C4\u5212\u6587\u4EF6\u3002</div>`;
      return;
    }
    grid.innerHTML = state.slots.map((s) => {
      const active = s.file === state.activePlanFile ? "slot-card active" : "slot-card";
      const tag = s.is_example ? `<span class="tag">\u793A\u4F8B\u4FDD\u62A4</span>` : `<span class="tag tag-ok">\u9879\u76EE\u69FD\u4F4D</span>`;
      return `
        <div class="${active}" data-plan-file="${esc(s.file)}">
          <div class="slot-top"><span>${esc(s.project)}</span>${tag}</div>
          <div class="muted">${esc(s.site || "\u672A\u586B\u7AD9\u70B9")} \xB7 ${s.devices} \u53F0\u8BBE\u5907 \xB7 ${s.vlans} \u4E2A VLAN</div>
          <div class="muted mono">${esc(s.file)}</div>
        </div>
      `;
    }).join("");
    $qsa(".slot-card", grid).forEach((el) => {
      el.addEventListener("click", () => openPlanFile(el.dataset.planFile));
    });
  }
  function vendorSelectOptions(selected) {
    const list = state.vendors.length ? state.vendors : [
      { id: "huawei_vrp", name: "\u534E\u4E3A VRP" },
      { id: "h3c_comware", name: "\u534E\u4E09 Comware" },
      { id: "cisco_ios", name: "\u601D\u79D1 IOS" }
    ];
    return list.map((v) => `<option value="${esc(v.id)}" ${v.id === selected ? "selected" : ""}>${esc(v.id)}</option>`).join("");
  }
  function syncVisualFromPlanObj() {
    const p = state.planObj || {};
    $setVal("pfProject", p.project || "");
    $setVal("pfSite", p.site || "");
    $setVal("pfMgmtVlan", p.management_vlan ?? 99);
    $setVal("pfUpdated", p.updated || "");
    const vlans = Array.isArray(p.vlans) ? p.vlans : [];
    const vTbody = document.querySelector("#vlanVisualTable tbody");
    vTbody.innerHTML = vlans.map(
      (v, idx) => `
      <tr data-v-idx="${idx}">
        <td><input class="cell-in mono" data-vk="id" type="number" value="${esc(v.id ?? "")}" /></td>
        <td><input class="cell-in" data-vk="name" value="${esc(v.name ?? "")}" /></td>
        <td><input class="cell-in mono" data-vk="subnet" value="${esc(v.subnet ?? "")}" /></td>
        <td><input class="cell-in mono" data-vk="gateway" value="${esc(v.gateway ?? "")}" /></td>
        <td><input class="cell-in" data-vk="note" value="${esc(v.note ?? "")}" /></td>
        <td><button class="btn btn-xs btn-danger" data-del-vlan="${idx}">\u5220</button></td>
      </tr>`
    ).join("");
    const devs = Array.isArray(p.devices) ? p.devices : [];
    const dTbody = document.querySelector("#deviceVisualTable tbody");
    dTbody.innerHTML = devs.map(
      (d, idx) => `
      <tr data-d-idx="${idx}">
        <td><input class="cell-in mono" data-dk="hostname" value="${esc(d.hostname || d.id || "")}" /></td>
        <td><input class="cell-in" data-dk="role" value="${esc(d.role || "access")}" /></td>
        <td><select class="cell-in mono" data-dk="vendor">${vendorSelectOptions(d.vendor)}</select></td>
        <td><input class="cell-in mono" data-dk="model" value="${esc(d.model || "")}" /></td>
        <td><input class="cell-in mono" data-dk="mgmt_ip" value="${esc(d.mgmt_ip || "")}" /></td>
        <td class="row-gap">
          <button class="btn btn-xs" data-gen-cli="${idx}" title="\u6309\u8BE5\u8BBE\u5907\u89C4\u5212\u751F\u6210\u57FA\u7840\u547D\u4EE4\u5E76\u9001\u5165\u5B89\u5168\u4E0B\u53D1\u89C6\u56FE">\u9001\u5165\u4E0B\u53D1</button>
          <button class="btn btn-xs btn-danger" data-del-dev="${idx}">\u5220</button>
        </td>
      </tr>`
    ).join("");
    vTbody.querySelectorAll("input").forEach((inp) => {
      inp.addEventListener("input", pullPlanObjFromVisual);
    });
    $qsa("[data-del-vlan]", vTbody).forEach((btn) => {
      btn.addEventListener("click", () => {
        state.planObj.vlans.splice(Number(btn.dataset.delVlan), 1);
        syncEditorAndVisual();
      });
    });
    dTbody.querySelectorAll("input, select").forEach((inp) => {
      inp.addEventListener("input", pullPlanObjFromVisual);
      inp.addEventListener("change", pullPlanObjFromVisual);
    });
    $qsa("[data-del-dev]", dTbody).forEach((btn) => {
      btn.addEventListener("click", () => {
        state.planObj.devices.splice(Number(btn.dataset.delDev), 1);
        syncEditorAndVisual();
      });
    });
    $qsa("[data-gen-cli]", dTbody).forEach((btn) => {
      btn.addEventListener("click", () => sendDevicePlanToApply(Number(btn.dataset.genCli)));
    });
  }
  function pullPlanObjFromVisual() {
    if (!state.planObj) state.planObj = {};
    state.planObj.project = $val("pfProject").trim();
    state.planObj.site = $val("pfSite").trim();
    const mv = Number($val("pfMgmtVlan"));
    if (mv > 0) state.planObj.management_vlan = mv;
    state.planObj.updated = $val("pfUpdated").trim();
    if (!Array.isArray(state.planObj.vlans)) state.planObj.vlans = [];
    $qsa("#vlanVisualTable tbody tr").forEach((tr) => {
      const idx = Number(tr.dataset.vIdx);
      const target = state.planObj.vlans[idx] || {};
      $qsa("[data-vk]", tr).forEach((el) => {
        const k = el.dataset.vk;
        target[k] = k === "id" ? Number(el.value) || 1 : el.value;
      });
      state.planObj.vlans[idx] = target;
    });
    if (!Array.isArray(state.planObj.devices)) state.planObj.devices = [];
    $qsa("#deviceVisualTable tbody tr").forEach((tr) => {
      const idx = Number(tr.dataset.dIdx);
      const target = state.planObj.devices[idx] || {};
      $qsa("[data-dk]", tr).forEach((el) => {
        const k = el.dataset.dk;
        target[k] = el.value;
        if (k === "hostname" && !target.id) target.id = el.value.toLowerCase();
      });
      state.planObj.devices[idx] = target;
    });
    $setVal("planJsonEditor", JSON.stringify(state.planObj, null, 2));
  }
  function syncEditorAndVisual() {
    $setVal("planJsonEditor", JSON.stringify(state.planObj, null, 2));
    syncVisualFromPlanObj();
  }
  function sendDevicePlanToApply(devIdx) {
    const dev = state.planObj?.devices?.[devIdx];
    if (!dev) return;
    const vendorId = dev.vendor || "huawei_vrp";
    const vlans = (state.planObj?.vlans || []).map((v) => v.id).filter(Boolean);
    const isHuaweiLike = vendorId === "huawei_vrp" || vendorId === "h3c_comware";
    const lines = [];
    if (isHuaweiLike) {
      lines.push("system-view");
      if (dev.hostname) lines.push(`sysname ${dev.hostname}`);
      vlans.forEach((id) => {
        lines.push(`vlan ${id}`);
        lines.push("quit");
      });
      lines.push("return");
    } else {
      lines.push("configure terminal");
      if (dev.hostname) lines.push(`hostname ${dev.hostname}`);
      vlans.forEach((id) => {
        lines.push(`vlan ${id}`);
        lines.push("exit");
      });
      lines.push("end");
    }
    $setVal("applyVendorSelect", vendorId);
    $setVal("applyMgmtVlanInput", state.planObj?.management_vlan ?? 99);
    $setVal("applyCommandsEditor", lines.join("\n"));
    switchView("apply");
    toast(`\u5DF2\u5C06\u8BBE\u5907 ${dev.hostname || dev.id} \u7684\u57FA\u7840\u89C4\u5212\u547D\u4EE4\u8F7D\u5165\u5B89\u5168\u4E0B\u53D1\u5DE5\u4F5C\u53F0`);
  }
  async function openPlanFile(file) {
    const res = await api("/api/plan?file=" + encodeURIComponent(file));
    if (!res.ok) {
      toast(res.error || "\u8BFB\u53D6\u65B9\u6848\u5931\u8D25", true);
      return;
    }
    state.activePlanFile = res.file;
    document.getElementById("activePlanTitle").textContent = res.file;
    const slot = state.slots.find((s) => s.file === res.file);
    const isEx = !!(slot && slot.is_example);
    state.activePlanIsExample = isEx;
    document.getElementById("activePlanBadge").textContent = isEx ? "\u793A\u4F8B\u4FDD\u62A4\uFF08\u53EF\u6539\u4E0D\u53EF\u5220\uFF09" : "\u53EF\u8BFB\u5199\u9879\u76EE";
    $btn("savePlanBtn").disabled = false;
    $btn("deletePlanBtn").disabled = isEx;
    $setVal("planJsonEditor", res.text);
    try {
      state.planObj = JSON.parse(res.text);
      syncVisualFromPlanObj();
    } catch (e) {
      state.planObj = null;
      toast("JSON \u89E3\u6790\u63D0\u793A\uFF1A" + errMsg(e), true);
    }
    renderSlotsStrip();
  }
  async function loadPlans(keepActive = true) {
    const res = await api("/api/plans");
    state.slots = res.slots || [];
    renderSlotsStrip();
    syncHandoverPlanSelect();
    if (keepActive && state.activePlanFile && state.slots.some((s) => s.file === state.activePlanFile)) {
      return;
    }
    if (state.slots.length > 0) {
      await openPlanFile(state.slots[0].file);
    }
  }
  function arrayBufferToBase64(buf) {
    const bytes = new Uint8Array(buf);
    const chunk = 32768;
    let binary = "";
    for (let i = 0; i < bytes.length; i += chunk) {
      binary += String.fromCharCode.apply(null, Array.from(bytes.subarray(i, i + chunk)));
    }
    return btoa(binary);
  }
  function importSheetKey(t2) {
    return `${t2.file}|${t2.sheet}`;
  }
  function sheetTypeLabel(type) {
    const map = { devices: "\u8BBE\u5907\u6E05\u5355", vlans: "VLAN \u89C4\u5212", ports: "\u7AEF\u53E3\u6620\u5C04", unknown: "\u672A\u8BC6\u522B" };
    return map[type] || "\u672A\u8BC6\u522B";
  }
  function buildPlanFromImport(preview) {
    const plan = {
      project: "\u8868\u683C\u5BFC\u5165\u65B9\u6848",
      site: "",
      updated: todayDateStr(),
      management_vlan: 99,
      vlans: [],
      devices: [],
      links: []
    };
    const vlanSet = /* @__PURE__ */ new Map();
    const devMap = /* @__PURE__ */ new Map();
    const devices = [];
    const vlans = [];
    const portRecords = [];
    for (const t2 of preview.tables || []) {
      if (t2.sheet_type === "vlans") {
        for (const r of t2.records || []) {
          const id = Number(r.id);
          if (!id || vlanSet.has(id)) continue;
          const v = {
            id,
            name: r.name || "",
            subnet: r.subnet || "",
            gateway: r.gateway || "",
            note: r.note || ""
          };
          vlanSet.set(id, v);
          vlans.push(v);
        }
      } else if (t2.sheet_type === "devices") {
        for (const r of t2.records || []) {
          const key = String(r.id || r.hostname || "").toLowerCase();
          if (!key || devMap.has(key)) continue;
          const d = {
            id: r.id || key,
            hostname: r.hostname || r.id || key,
            role: r.role || "access",
            vendor: r.vendor || "huawei_vrp",
            model: r.model || "",
            mgmt_ip: r.mgmt_ip || ""
          };
          if (r.mgmt_mask) d.mgmt_mask = r.mgmt_mask;
          if (r.default_gw) d.default_gw = r.default_gw;
          if (r.baud) d.baud = Number(r.baud);
          devMap.set(key, d);
          devices.push(d);
        }
      } else if (t2.sheet_type === "ports") {
        for (const r of t2.records || []) portRecords.push(r);
      }
    }
    for (const r of portRecords) {
      const key = String(r.device || "").trim().toLowerCase();
      let dev = devMap.get(key);
      if (!dev && key) {
        dev = {
          id: key.replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "") || "device-" + (devices.length + 1),
          hostname: r.device,
          role: "access",
          vendor: "huawei_vrp",
          model: "",
          mgmt_ip: ""
        };
        devMap.set(key, dev);
        devices.push(dev);
      }
      if (!dev) continue;
      if (r.type === "trunk") {
        if (!Array.isArray(dev.trunks)) dev.trunks = [];
        const dup = dev.trunks.some((t2) => t2.port === r.port);
        if (!dup) {
          dev.trunks.push({
            port: r.port,
            allow_vlans: Array.isArray(r.allow_vlans) ? r.allow_vlans : [],
            desc: r.desc || ""
          });
        }
      } else {
        if (!Array.isArray(dev.access)) dev.access = [];
        const dup = dev.access.some((a) => a.ports === r.port && a.vlan === r.vlan);
        if (!dup) {
          dev.access.push({ ports: r.port, vlan: Number(r.vlan) || 1, desc: r.desc || "" });
        }
      }
    }
    plan.vlans = vlans;
    plan.devices = devices;
    return plan;
  }
  function renderImportPreview() {
    const box = document.getElementById("importPreviewBox");
    const meta = document.getElementById("tabularImportMeta");
    const preview = state.importPreview;
    if (!box) return;
    if (!preview) {
      box.innerHTML = "";
      if (meta) meta.textContent = "\u7B49\u5F85\u89E3\u6790...";
      return;
    }
    const tables = preview.tables || [];
    const totalRows = tables.reduce((s, t2) => s + (t2.row_count || 0), 0);
    if (meta) {
      meta.textContent = `\u8BC6\u522B\u5230 ${tables.length} \u4E2A\u5DE5\u4F5C\u8868 / ${totalRows} \u6761\u8BB0\u5F55`;
    }
    const typeOptions = ["devices", "vlans", "ports"];
    const globalWarn = (preview.warnings || []).length ? `<div class="finding-row warn mb-10"><strong>\u6587\u4EF6\u7EA7\u63D0\u793A\uFF1A</strong>${esc((preview.warnings || []).join("\uFF1B"))}</div>` : "";
    box.innerHTML = globalWarn + tables.map((t2, ti) => {
      const key = importSheetKey(t2);
      const type = state.importOverrides[key] || t2.sheet_type || "unknown";
      const warns = (t2.warnings || []).length ? `<div class="finding-row warn mt-6"><strong>\u5B57\u6BB5\u544A\u8B66\uFF1A</strong>${esc((t2.warnings || []).join("\uFF1B"))}</div>` : "";
      const rows = (t2.records || []).slice(0, 8);
      const cols = t2.columns && t2.columns.length ? t2.columns : t2.headers || [];
      const previewTable = rows.length ? `<div class="import-preview-table-wrap"><table class="import-preview-table"><thead><tr>${cols.map((c) => `<th>${esc(c)}</th>`).join("")}</tr></thead><tbody>${rows.map(
        (r) => `<tr>${cols.map((c) => {
          const v = r[c];
          return `<td>${esc(Array.isArray(v) ? v.join(",") : v ?? "")}</td>`;
        }).join("")}</tr>`
      ).join("")}</tbody></table></div>` : `<div class="muted mt-6">\u8BE5\u5DE5\u4F5C\u8868\u6682\u65E0\u53EF\u7528\u8BB0\u5F55\uFF0C\u8BF7\u624B\u52A8\u9009\u62E9\u5F52\u7C7B\u540E\u91CD\u65B0\u89E3\u6790\u3002</div>`;
      return `<div class="asset-transfer-card mb-10" data-import-table="${ti}">
          <div class="row-gap">
            <strong>${esc(t2.file)} / ${esc(t2.sheet)}</strong>
            <span class="tag ${type === "unknown" ? "tag-warn" : "tag-ok"}">${t2.row_count || 0} \u6761\u8BB0\u5F55</span>
            <label class="row-gap muted">\u5F52\u7C7B\uFF1A
              <select class="import-sheet-select" data-import-type="${ti}">
                ${typeOptions.map((opt) => `<option value="${opt}" ${opt === type ? "selected" : ""}>${sheetTypeLabel(opt)}</option>`).join("")}
              </select>
            </label>
          </div>
          ${warns}
          ${previewTable}
        </div>`;
    }).join("");
    $qsa("[data-import-type]", box).forEach((sel) => {
      sel.addEventListener("change", async () => {
        const ti = Number(sel.dataset.importType);
        const t2 = tables[ti];
        if (!t2) return;
        const key = importSheetKey(t2);
        state.importOverrides[key] = sel.value;
        await parseImportPreview();
      });
    });
  }
  async function parseImportPreview() {
    if (!state.importFiles.length) return;
    const payload = {
      files: state.importFiles,
      overrides: state.importOverrides
    };
    const box = document.getElementById("importPreviewBox");
    if (box) box.innerHTML = `<span class="muted">\u6B63\u5728\u89E3\u6790\u8868\u683C\u4E0E\u8BC6\u522B\u7F16\u7801...</span>`;
    const res = await api("/api/import/preview", {
      method: "POST",
      body: JSON.stringify(payload)
    });
    if (!res.ok) {
      state.importPreview = null;
      if (box) box.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u89E3\u6790\u5BFC\u5165\u6587\u4EF6\u5931\u8D25")}</div>`;
      return;
    }
    state.importPreview = res;
    renderImportPreview();
  }
  async function handleTabularFiles(fileList) {
    const files = Array.from(fileList || []);
    if (!files.length) return;
    const valid = files.filter((f) => /\.(xlsx|csv)$/i.test(f.name));
    if (!valid.length) {
      toast("\u8BF7\u9009\u62E9 .xlsx \u6216 .csv \u6587\u4EF6", true);
      return;
    }
    const entries = [];
    for (const f of valid) {
      const buf = await f.arrayBuffer();
      entries.push({ name: f.name, data_base64: arrayBufferToBase64(buf) });
    }
    state.importFiles = entries;
    state.importOverrides = {};
    document.getElementById("tabularImportCard").classList.remove("hidden");
    await parseImportPreview();
  }
  function openImportFilePicker() {
    document.getElementById("importTabularFileInput")?.click();
  }
  async function downloadTemplateXlsx() {
    const res = await api("/api/import/template");
    if (!res.ok) {
      toast(res.error || "\u751F\u6210\u5BFC\u5165\u6A21\u677F\u5931\u8D25", true);
      return;
    }
    const a = document.createElement("a");
    a.href = res.download_url;
    a.download = res.file_name || "SwitchKit-Import-Template.xlsx";
    a.click();
    toast(t("\u5DF2\u4E0B\u8F7D\u6807\u51C6\u5BFC\u5165\u6A21\u677F", "Standard import template downloaded"));
  }
  function currentCollectedConfig() {
    const d = state.lastApply;
    if (d && (d.after_cfg || d.before_cfg)) {
      return {
        content: d.after_cfg || d.before_cfg,
        name: state.lastApply.vendor_id || "device"
      };
    }
    const disc = state.lastDiscover;
    if (disc && disc.config_text) {
      return {
        content: disc.config_text,
        name: disc.hostname || disc.prompt || "device"
      };
    }
    return null;
  }
  async function applyImportPreviewToPlan() {
    const preview = state.importPreview;
    if (!preview) {
      toast("\u8BF7\u5148\u9009\u62E9\u5E76\u89E3\u6790\u5BFC\u5165\u6587\u4EF6", true);
      return;
    }
    if (state.importFiles.length) {
      const re = await api("/api/import/preview", {
        method: "POST",
        body: JSON.stringify({ files: state.importFiles, overrides: state.importOverrides })
      });
      if (!re.ok) {
        toast(re.error || "\u89E3\u6790\u5BFC\u5165\u6587\u4EF6\u5931\u8D25", true);
        return;
      }
      state.importPreview = re;
      renderImportPreview();
    }
    const plan = buildPlanFromImport(state.importPreview);
    if (!plan.vlans.length && !plan.devices.length) {
      toast("\u8BC6\u522B\u7ED3\u679C\u4E3A\u7A7A\uFF0C\u6682\u65E0\u53EF\u5BFC\u5165\u7684\u8BB0\u5F55\uFF08\u8BF7\u68C0\u67E5\u5F52\u7C7B\u6216\u8868\u5934\uFF09", true);
      return;
    }
    return plan;
  }
  async function applyImportToNewSlot() {
    const plan = await applyImportPreviewToPlan();
    if (!plan) return;
    let name = $val("importTargetPlanName").trim();
    if (!name) {
      const base = (state.importFiles[0]?.name || "import").replace(/\.[^.]+$/, "");
      name = `${base}_${Date.now() % 1e5}.json`;
    }
    if (!name.toLowerCase().endsWith(".json")) name += ".json";
    plan.project = name.replace(/\.json$/i, "");
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: name, plan }) });
    if (!res.ok) {
      toast(res.error || "\u5BFC\u5165\u5230\u65B0\u69FD\u4F4D\u5931\u8D25", true);
      return;
    }
    state.activePlanFile = res.file;
    await Promise.all([loadHealth(), loadPlans(true)]);
    await openPlanFile(res.file);
    resetImportPreview();
    toast(`\u5DF2\u5BFC\u5165\u5230\u65B0\u69FD\u4F4D ${res.file}\uFF08${plan.devices.length} \u53F0\u8BBE\u5907 / ${plan.vlans.length} \u4E2A VLAN\uFF09`);
  }
  async function applyImportMergeToCurrent() {
    if (!state.activePlanFile || !state.planObj) {
      toast("\u8BF7\u5148\u6253\u5F00\u4E00\u4E2A\u65B9\u6848\u69FD\u4F4D", true);
      return;
    }
    const imported = await applyImportPreviewToPlan();
    if (!imported) return;
    let current;
    try {
      current = JSON.parse($val("planJsonEditor"));
    } catch {
      current = state.planObj;
    }
    if (!Array.isArray(current.vlans)) current.vlans = [];
    if (!Array.isArray(current.devices)) current.devices = [];
    const existVlanIds = new Set(current.vlans.map((v) => Number(v.id)));
    let addedVlans = 0;
    for (const v of imported.vlans) {
      if (!existVlanIds.has(Number(v.id))) {
        current.vlans.push(v);
        existVlanIds.add(Number(v.id));
        addedVlans += 1;
      }
    }
    const existDevKeys = new Set(current.devices.map((d) => String(d.id || d.hostname || "").toLowerCase()));
    let addedDevices = 0;
    for (const d of imported.devices) {
      const key = String(d.id || d.hostname || "").toLowerCase();
      if (!key || existDevKeys.has(key)) continue;
      current.devices.push(d);
      existDevKeys.add(key);
      addedDevices += 1;
    }
    const res = await api("/api/plans", {
      method: "POST",
      body: JSON.stringify({ file: state.activePlanFile, text: JSON.stringify(current, null, 2) })
    });
    if (!res.ok) {
      toast(res.error || "\u5408\u5E76\u4FDD\u5B58\u5931\u8D25", true);
      return;
    }
    state.planObj = current;
    $setVal("planJsonEditor", JSON.stringify(current, null, 2));
    syncVisualFromPlanObj();
    await Promise.all([loadHealth(), loadPlans(true)]);
    resetImportPreview();
    toast(`\u5DF2\u5408\u5E76\u5230\u5F53\u524D\u65B9\u6848\uFF1A\u65B0\u589E ${addedDevices} \u53F0\u8BBE\u5907 / ${addedVlans} \u4E2A VLAN`);
  }
  function resetImportPreview() {
    state.importFiles = [];
    state.importOverrides = {};
    state.importPreview = null;
    const card = document.getElementById("tabularImportCard");
    if (card) card.classList.add("hidden");
    const box = document.getElementById("importPreviewBox");
    if (box) box.innerHTML = "";
  }
  async function importDeviceConfigFile(file) {
    if (!file) return;
    const text = await file.text();
    const device_name = $val("deviceCfgImportName").trim();
    const res = await api("/api/device-config/import", {
      method: "POST",
      body: JSON.stringify({
        device_name,
        file_name: file.name,
        content: text,
        ext: file.name.toLowerCase().endsWith(".txt") ? "txt" : "cfg"
      })
    });
    const box = document.getElementById("deviceCfgImportResult");
    if (!res.ok) {
      box.innerHTML = `<span class="tag tag-crit">\u5BFC\u5165\u5931\u8D25</span> <span class="ml-8">${esc(res.error || "")}</span>`;
      toast(res.error || "\u5BFC\u5165\u8BBE\u5907\u914D\u7F6E\u5931\u8D25", true);
      return;
    }
    box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">\u57FA\u7EBF\u5DF2\u4FDD\u5B58</span> <code class="ml-8">${esc(res.baseline_file)}</code><div class="muted mt-6">${esc(res.diff_summary || "")}\uFF08${res.lines} \u884C / ${res.chars} \u5B57\u7B26\uFF09</div></div>`;
    if (res.diff && res.diff.ok) {
      renderDiffReport(res.diff);
    }
    await refreshBackupsList();
    toast(`\u5DF2\u5BFC\u5165\u8BBE\u5907\u914D\u7F6E\u57FA\u7EBF ${res.baseline_file}`);
  }
  async function exportDeviceConfigFrom(content, deviceName, sourceLabel) {
    if (!content || !content.trim()) {
      toast(sourceLabel === "\u547D\u4EE4\u811A\u672C" ? "\u5F53\u524D\u547D\u4EE4\u6E05\u5355\u4E3A\u7A7A\uFF0C\u65E0\u6CD5\u5BFC\u51FA" : "\u5C1A\u672A\u91C7\u96C6\u6216\u586B\u5199\u53EF\u5BFC\u51FA\u7684\u8BBE\u5907\u914D\u7F6E\uFF0C\u8BF7\u5148\u6267\u884C\u53EA\u8BFB\u6478\u5E95", true);
      return;
    }
    const ext = $val("deviceCfgExportFormat") || "cfg";
    const res = await api("/api/device-config/export", {
      method: "POST",
      body: JSON.stringify({
        device_name: deviceName || "",
        content,
        ext,
        source_label: sourceLabel
      })
    });
    const box = document.getElementById("deviceCfgExportResult");
    if (!res.ok) {
      box.innerHTML = `<span class="tag tag-crit">\u5BFC\u51FA\u5931\u8D25</span> <span class="ml-8">${esc(res.error || "")}</span>`;
      toast(res.error || "\u5BFC\u51FA\u8BBE\u5907\u914D\u7F6E\u5931\u8D25", true);
      return;
    }
    box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">\u5DF2\u5BFC\u51FA</span> <code class="ml-8">${esc(res.file_name)}</code> <a class="btn btn-xs ml-8" href="${esc(res.download_url)}" download="${esc(res.file_name)}">\u4E0B\u8F7D</a></div>`;
    const a = document.createElement("a");
    a.href = res.download_url;
    a.download = res.file_name;
    a.click();
    toast(`\u5DF2\u5BFC\u51FA ${res.file_name}`);
  }
  function collectLocalPortableUi() {
    let customSnippets = {};
    try {
      customSnippets = JSON.parse(localStorage.getItem("switchkit_v2_custom_snippets") || "{}");
    } catch {
    }
    let handoverMeta = {};
    try {
      handoverMeta = JSON.parse(localStorage.getItem("switchkit_v2_handover_meta") || "{}");
    } catch {
    }
    return {
      lang: state.lang === "en" ? "en" : "zh-CN",
      theme: localStorage.getItem("switchkit_v2_theme_pref") || "system",
      log_highlight: state.logHighlight,
      custom_snippets: customSnippets,
      handover_meta: handoverMeta
    };
  }
  async function exportPortableSettings() {
    const res = await api("/api/settings/portable/export", {
      method: "POST",
      body: JSON.stringify({ ui: collectLocalPortableUi() })
    });
    const hint = document.getElementById("portableExportHint");
    if (!res.ok) {
      hint.textContent = res.error || "\u5BFC\u51FA\u5931\u8D25";
      toast(res.error || "\u5BFC\u51FA\u4FBF\u643A\u8BBE\u7F6E\u5931\u8D25", true);
      return;
    }
    hint.textContent = `${res.file_name} \xB7 ${res.profile_count} \u4E2A\u6A21\u578B\u914D\u7F6E \xB7 \u5DF2\u8131\u654F`;
    const a = document.createElement("a");
    a.href = res.download_url;
    a.download = res.file_name;
    a.click();
    toast(`\u5DF2\u5BFC\u51FA\u8131\u654F\u4FBF\u643A\u8BBE\u7F6E ${res.file_name}`);
  }
  function applyPortableUi(ui) {
    if (!ui) return;
    if (ui.theme && ["system", "light", "dark"].includes(ui.theme)) {
      setThemePreference(ui.theme);
    }
    if (typeof ui.log_highlight === "boolean") {
      applyLogHighlightMode(ui.log_highlight);
    }
    if (ui.custom_snippets && typeof ui.custom_snippets === "object") {
      try {
        localStorage.setItem("switchkit_v2_custom_snippets", JSON.stringify(ui.custom_snippets));
      } catch {
      }
    }
    if (ui.handover_meta && typeof ui.handover_meta === "object") {
      try {
        const prev = JSON.parse(localStorage.getItem("switchkit_v2_handover_meta") || "{}");
        localStorage.setItem("switchkit_v2_handover_meta", JSON.stringify({ ...prev, ...ui.handover_meta }));
      } catch {
      }
    }
    if (ui.lang && (ui.lang === "en" || ui.lang === "zh-CN")) {
      const target = ui.lang === "en" ? "en" : "zh-CN";
      if (state.lang !== target) applyLanguage(target, true);
    } else if (isEn()) {
      translateNode(document.body);
    }
    try {
      renderSnippetsBar2();
    } catch {
    }
    try {
      loadHandoverMeta();
    } catch {
    }
    try {
      rerenderForLanguage();
    } catch {
    }
  }
  async function importPortableSettingsFile(file) {
    if (!file) return;
    const hint = document.getElementById("portableImportHint");
    let raw = "";
    try {
      raw = await file.text();
    } catch {
      hint.textContent = "\u8BFB\u53D6\u6587\u4EF6\u5931\u8D25";
      return;
    }
    const res = await api("/api/settings/portable/import", {
      method: "POST",
      body: JSON.stringify({ raw })
    });
    if (!res.ok) {
      hint.textContent = res.error || "\u5BFC\u5165\u5931\u8D25";
      toast(res.error || "\u5BFC\u5165\u4FBF\u643A\u8BBE\u7F6E\u5931\u8D25", true);
      return;
    }
    if (res.ai_settings) {
      state.aiSettings = res.ai_settings;
      renderAiSettings();
    }
    if (res.update_source) {
      state.updateSettings = {
        source: res.update_source,
        custom_mirror_prefix: res.update_mirror || ""
      };
      $setVal("updateSourceSelect", state.updateSettings.source);
      $setVal("updateMirrorInput", state.updateSettings.custom_mirror_prefix);
      renderUpdateSettingsHint();
    }
    applyPortableUi(res.ui);
    const msg = t(
      `\u5DF2\u5BFC\u5165\u4FBF\u643A\u8BBE\u7F6E\uFF1A\u65B0\u589E ${res.profiles_added ?? 0} \u4E2A\u914D\u7F6E\u3001\u66F4\u65B0 ${res.profiles_updated ?? 0} \u4E2A\u914D\u7F6E\uFF0C\u4FDD\u7559\u672C\u5730\u5BC6\u94A5 ${res.keys_preserved ?? 0} \u4E2A`,
      `Imported portable settings: ${res.profiles_added ?? 0} profile(s) added, ${res.profiles_updated ?? 0} updated, ${res.keys_preserved ?? 0} local key(s) preserved`
    );
    hint.textContent = msg;
    toast(msg);
  }
  async function loadSerialPorts() {
    const res = await api("/api/ports");
    const sel = document.getElementById("serialPortSelect");
    const ports = res.ports || [];
    if (!ports.length) {
      sel.innerHTML = `<option value="">\u672A\u68C0\u6D4B\u5230\u672C\u673A COM \u53E3</option>`;
      return;
    }
    sel.innerHTML = ports.map((p) => {
      const desc = [p.port_name, p.product || p.manufacturer || p.port_type].filter(Boolean).join(" \xB7 ");
      return `<option value="${esc(p.port_name)}">${esc(desc)}</option>`;
    }).join("");
  }
  async function runProbe() {
    const strip = document.getElementById("probeResultStrip");
    strip.innerHTML = `<span class="muted">\u6B63\u5728\u63A2\u6D4B\u901A\u9053\u63D0\u793A\u7B26...</span>`;
    const res = await api("/api/probe", {
      method: "POST",
      body: JSON.stringify(buildTransportPayload())
    });
    if (!res.ok) {
      strip.innerHTML = `<span class="tag tag-crit">\u63A2\u6D4B\u5931\u8D25</span> <span class="ml-8">${esc(res.error)}</span>`;
      return;
    }
    strip.innerHTML = `
    <span class="tag tag-ok">\u901A\u9053\u5C31\u7EEA</span>
    <span class="ml-8">\u7C7B\u578B\uFF1A<code>${esc(res.transport)}</code></span>
    ${res.baud ? `<span class="ml-8">\u547D\u4E2D\u6CE2\u7279\u7387\uFF1A<code>${esc(res.baud)}</code></span>` : ""}
    <span class="ml-8">\u8BC6\u522B\u63D0\u793A\u7B26\uFF1A<code>${esc(res.prompt || "(\u65E0\u63D0\u793A\u7B26)")}</code></span>
  `;
  }
  async function runDiscover(overrideExtraCmds = null) {
    const box = document.getElementById("discoverOutputArea");
    box.innerHTML = `<span class="muted">\u6B63\u5728\u6267\u884C\u53EA\u8BFB\u8BBE\u5907\u6478\u5E95...</span>`;
    const rawExtra = overrideExtraCmds !== null ? overrideExtraCmds : $val("discoverExtraCmds");
    const extra_readonly_cmds = rawExtra.split(/[,\n]/).map((s) => s.trim()).filter(Boolean);
    const sanitize = $checked("discoverSanitizeCheck");
    const res = await api("/api/discover", {
      method: "POST",
      body: JSON.stringify({
        ...buildTransportPayload(),
        extra_readonly_cmds,
        sanitize
      })
    });
    if (!res.ok) {
      box.innerHTML = `
      <div class="finding-row critical">
        <strong>${res.blocked ? "\u5B89\u5168\u4FDD\u62A4\uFF1A\u5DF2\u62E6\u622A\u975E\u53EA\u8BFB\u547D\u4EE4" : "\u53EA\u8BFB\u6478\u5E95\u672A\u5B8C\u6210"}</strong>
        <div class="mt-6 mono">${esc(res.error || res.block_reason || "\u672A\u77E5\u9519\u8BEF")}</div>
      </div>
    `;
      toast(res.error || "\u5DF2\u62E6\u622A\u975E\u53EA\u8BFB\u547D\u4EE4", true);
      return;
    }
    state.lastDiscover = res;
    if (res.detected_vendor_id && state.vendors.some((v) => v.id === res.detected_vendor_id)) {
      $setVal("hcVendorSelect", res.detected_vendor_id);
      $setVal("applyVendorSelect", res.detected_vendor_id);
    }
    const stepsHtml = (res.steps || []).map(
      (st) => `
      <details class="raw-fold">
        <summary><code>${esc(st.command)}</code> \xB7 ${st.recognized ? t("\u5DF2\u8BC6\u522B", "Recognized") : t("\u8BBE\u5907\u4E0D\u652F\u6301\u5DF2\u8DF3\u8FC7", "Unsupported, skipped")} (${st.duration_ms} ms)</summary>
        ${renderLogPreBlock(st.output)}
      </details>`
    ).join("");
    box.className = "";
    box.innerHTML = `
    <div class="form-grid-4 mb-10">
      <div class="subcard"><span class="muted">\u8BC6\u522B\u54C1\u724C\u65B9\u8A00</span><div><strong>${esc(res.detected_vendor_id || "\u672A\u77E5/\u901A\u7528")}</strong> (${esc(res.cli_family || "-")})</div></div>
      <div class="subcard"><span class="muted">\u4E3B\u673A\u540D / \u63D0\u793A\u7B26</span><div class="mono"><strong>${esc(res.hostname || "-")}</strong> \xB7 ${esc(res.prompt || "-")}</div></div>
      <div class="subcard"><span class="muted">\u578B\u53F7\u7EBF\u7D22</span><div class="mono"><strong>${esc(res.model_hint || "\u5F85\u4EBA\u5DE5\u6838\u5BF9\u94ED\u724C")}</strong></div></div>
      <div class="subcard"><span class="muted">\u7248\u672C\u6458\u8981</span><div>${esc(res.version_summary || "-")}</div></div>
    </div>
    <div class="subcard">
      <strong>\u53EA\u8BFB\u63A2\u6D4B\u56DE\u663E\u660E\u7EC6\uFF08\u5171 ${(res.steps || []).length} \u6B65${sanitize ? " \xB7 \u5DF2\u9690\u85CF\u654F\u611F\u4FE1\u606F" : ""}\uFF09</strong>
      ${stepsHtml || "<div class='muted mt-6'>\u65E0\u6B65\u9AA4\u8F93\u51FA</div>"}
    </div>
  `;
  }
  async function runHealthcheck() {
    const vendor_id = $val("hcVendorSelect") || "huawei_vrp";
    const categories = $qsa("input[name='hcCat']:checked").map((c) => c.value);
    const kw = $val("hcKeywordInput").trim();
    const listBox = document.getElementById("hcSectionsList");
    listBox.innerHTML = `<span class="muted">\u6B63\u5728\u6267\u884C\u53EA\u8BFB\u4F53\u68C0...</span>`;
    const res = await api("/api/healthcheck", {
      method: "POST",
      body: JSON.stringify({
        ...buildTransportPayload(),
        vendor_id,
        categories,
        keyword: kw || null
      })
    });
    if (!res.ok) {
      listBox.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u4F53\u68C0\u5931\u8D25")}</div>`;
      return;
    }
    state.lastHealthcheck = res;
    const counts = res.summary_counts || { critical: 0, warn: 0, ok: 0 };
    const statusMap = { critical: "\u9AD8\u5371\u5F02\u5E38", warn: "\u5B58\u5728\u63D0\u9192", ok: "\u5065\u5EB7\u6B63\u5E38", healthy: "\u5065\u5EB7\u6B63\u5E38" };
    document.getElementById("hcOverallVal").textContent = statusMap[res.overall_status] || res.overall_status;
    document.getElementById("hcCritCount").textContent = String(counts.critical ?? 0);
    document.getElementById("hcWarnCount").textContent = String(counts.warn ?? 0);
    document.getElementById("hcOkCount").textContent = String(counts.ok ?? 0);
    const hitsBox = document.getElementById("hcKeywordHitsBox");
    const hits = res.keyword_hits || [];
    if (kw) {
      hitsBox.classList.remove("hidden");
      hitsBox.className = "card mt-14";
      hitsBox.innerHTML = `
      <strong>\u5173\u952E\u5B57 <code>${esc(kw)}</code> \u5F52\u4E00\u5316\u5B9A\u4F4D\u7ED3\u679C\uFF08\u547D\u4E2D ${hits.length} \u884C\uFF09</strong>
      ${hits.length ? hits.map(
        (h) => `<div class="finding-row"><span class="tag">${esc(h.category)}</span> <code>${esc(h.command)}</code> \u7B2C ${h.line_number} \u884C\uFF1A<code class="ml-8">${esc(h.line)}</code></div>`
      ).join("") : `<div class="muted mt-6">\u672A\u5728\u672C\u6B21\u56DE\u663E\u4E2D\u5339\u914D\u5230\u8BE5 MAC / IP / \u5173\u952E\u5B57\u3002</div>`}
    `;
    } else {
      hitsBox.classList.add("hidden");
    }
    listBox.className = "mt-14";
    listBox.innerHTML = (res.sections || []).map((sec) => {
      const badgeCls = sec.status === "critical" ? "tag-crit" : sec.status === "warn" ? "tag-warn" : "tag-ok";
      const findingsHtml = (sec.findings || []).map(
        (f) => `
          <div class="finding-row ${esc(f.severity)}">
            <strong>[${esc(f.severity.toUpperCase())}] ${esc(f.message)}</strong>
            <div class="mono muted">\u547D\u4EE4: ${esc(f.command)} (\u7B2C ${f.line_number} \u884C) \u2192 ${esc(f.line)}</div>
          </div>`
      ).join("");
      return `
        <div class="hc-sec-card">
          <div class="slot-top">
            <strong>${esc(sec.title)} (${esc(sec.category)})</strong>
            <span class="tag ${badgeCls}">${esc(sec.status.toUpperCase())}</span>
          </div>
          <div class="muted mono">\u53EA\u8BFB\u6267\u884C\uFF1A${esc((sec.commands_run || []).join(" ; "))}</div>
          ${findingsHtml || `<div class="muted mt-6">\u672A\u68C0\u51FA\u5F02\u5E38\u6307\u6807\u3002</div>`}
          <details class="raw-fold">
            <summary>\u67E5\u770B\u672C\u9879\u539F\u59CB\u56DE\u663E</summary>
            ${renderLogPreBlock(sec.raw_output)}
          </details>
        </div>
      `;
    }).join("");
  }
  function getApplyCommandsList() {
    return $val("applyCommandsEditor").split("\n").map((s) => s.trimEnd()).filter((s) => s.trim().length > 0);
  }
  async function runPreflight() {
    const vendor_id = $val("applyVendorSelect") || "huawei_vrp";
    const management_vlan = Number($val("applyMgmtVlanInput")) || 99;
    const commands = getApplyCommandsList();
    const box = document.getElementById("preflightResultBox");
    const res = await api("/api/preflight", {
      method: "POST",
      body: JSON.stringify({ vendor_id, management_vlan, commands })
    });
    if (res.passed && (res.warn_count || 0) === 0) {
      box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">\u9884\u5BA1\u901A\u8FC7</span> <span class="ml-8">\u672A\u53D1\u73B0\u8986\u76D6 Trunk \u539F VLAN\u3001\u8BEF\u5173\u7BA1\u7406\u53E3/VLAN ${management_vlan} \u6216\u5220\u9ED8\u8BA4\u8DEF\u7531\u98CE\u9669\u3002</span></div>`;
    } else {
      box.innerHTML = (res.findings || []).map(
        (f) => `
        <div class="finding-row ${esc(f.severity)}">
          <strong>[${f.severity === "critical" ? "\u9632\u5931\u8054\u7EA2\u7EBF\u62E6\u622A" : "\u98CE\u9669\u63D0\u9192"}] \u7B2C ${f.line_index + 1} \u884C\uFF1A${esc(f.title)}</strong>
          <div class="mono mt-6">\u547D\u4E2D\u547D\u4EE4\uFF1A${esc(f.command)}</div>
          <div class="mt-6">${esc(f.detail)}</div>
          <div class="muted mt-6">\u5B89\u5168\u5EFA\u8BAE\uFF1A${esc(f.suggestion)}</div>
        </div>`
      ).join("");
    }
    return res;
  }
  function renderDiffReport(diffRes) {
    const box = document.getElementById("diffViewerBox");
    const badge = document.getElementById("diffStatsBadge");
    if (!diffRes || !diffRes.ok) {
      box.className = "diff-viewer empty-box";
      box.textContent = diffRes?.error || "\u6682\u65E0\u53EF\u5BF9\u6BD4\u7684\u914D\u7F6E\u5FEB\u7167";
      return;
    }
    const st = diffRes.stats || { added: 0, removed: 0, unchanged: 0 };
    badge.textContent = `+${st.added} \u65B0\u589E / -${st.removed} \u79FB\u9664 / ${st.unchanged} \u672A\u53D8`;
    box.className = "diff-viewer";
    box.innerHTML = (diffRes.lines || []).map((ln) => {
      const cls = ln.tag === "insert" ? "diff-insert" : ln.tag === "delete" ? "diff-delete" : "";
      const sym = ln.tag === "insert" ? "+" : ln.tag === "delete" ? "-" : " ";
      return `<div class="diff-line ${cls}"><span class="diff-num">${ln.old_line ?? ""}</span><span class="diff-num">${ln.new_line ?? ""}</span><span>${sym}</span><span>${esc(ln.content.replace(/\r?\n$/, ""))}</span></div>`;
    }).join("");
  }
  async function refreshBackupsList() {
    const res = await api("/api/backups");
    const files = res.backups || [];
    const opts = files.map((f) => `<option value="${esc(f.name)}">${esc(f.name)} (${f.size_bytes} B)</option>`).join("");
    document.getElementById("backupBeforeSelect").innerHTML = `<option value="">\u9009\u62E9\u5386\u53F2\u6539\u524D\u5FEB\u7167...</option>` + opts;
    document.getElementById("backupAfterSelect").innerHTML = `<option value="">\u9009\u62E9\u5386\u53F2\u6539\u540E\u5FEB\u7167...</option>` + opts;
  }
  async function runApply(dry_run) {
    const commands = getApplyCommandsList();
    if (!commands.length) {
      toast("\u8BF7\u5148\u8F93\u5165\u5F85\u4E0B\u53D1\u7684 CLI \u547D\u4EE4", true);
      return;
    }
    const pf = await runPreflight();
    if (!dry_run && !pf.passed) {
      const goOn = confirm(
        translateText(`\u9632\u5931\u8054\u7EA2\u7EBF\u9884\u5BA1\u68C0\u51FA ${pf.critical_count} \u9879\u9AD8\u5371\u5931\u8054\u98CE\u9669\uFF01
\u5F3A\u70C8\u5EFA\u8BAE\u5148\u6309\u63D0\u793A\u4FEE\u6B63\u547D\u4EE4\u3002\u786E\u5B9A\u4ECD\u8981\u7EE7\u7EED\u4E0B\u53D1\u5417\uFF1F`)
      );
      if (!goOn) return;
    }
    const vendor_id = $val("applyVendorSelect") || "huawei_vrp";
    const auto_activate = $checked("applyAutoActivateCheck");
    const vbox = document.getElementById("verifyReportBox");
    vbox.innerHTML = `<span class="muted">\u6B63\u5728\u6267\u884C${dry_run ? "\u9884\u6F14\u68C0\u67E5" : "\u914D\u7F6E\u4E0B\u53D1\u4E0E\u751F\u6548\u6838\u9A8C"}...</span>`;
    const res = await api("/api/apply", {
      method: "POST",
      body: JSON.stringify({
        ...buildTransportPayload(),
        vendor_id,
        commands,
        auto_activate,
        dry_run
      })
    });
    if (!res.ok) {
      vbox.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u4E0B\u53D1\u6267\u884C\u5931\u8D25")}</div>`;
      return;
    }
    state.lastApply = res;
    const vr = res.verify_report || {};
    const missing = vr.missing_items || [];
    const effective = vr.effective_items || [];
    const suggs = res.activation_suggestions || [];
    const diagBtn = document.getElementById("sendToAiDiagnoseBtn");
    diagBtn.classList.toggle("hidden", missing.length === 0 && !(vr.warnings || []).length);
    const suggHtml = suggs.map(
      (s) => `
      <div class="finding-row warn">
        <div class="slot-top">
          <strong>[\u751F\u6548\u89C4\u5219\u63D0\u9192 \xB7 ${esc(s.scope_or_stage)}] ${esc((s.suggested_commands || []).join(" / "))}</strong>
          <button class="btn btn-xs" data-append-cmd="${esc((s.suggested_commands || [])[0] || "")}">\u8FFD\u52A0\u5230\u547D\u4EE4\u6846</button>
        </div>
        <div>${esc(s.reason)} ${s.auto_executed ? t("\uFF08\u5DF2\u81EA\u52A8\u8865\u53D1\uFF09", "(auto-sent)") : t("\uFF08\u5F85\u4EBA\u5DE5\u786E\u8BA4\uFF09", "(pending manual confirmation)")}</div>
      </div>`
    ).join("");
    const missHtml = missing.map(
      (m) => `
      <div class="finding-row critical">
        <strong>[\u672A\u751F\u6548\u544A\u8B66] <code>${esc(m.command)}</code></strong>
        <div class="mt-6">${esc(m.reason)}</div>
        ${m.raw_output ? renderLogPreBlock(m.raw_output) : ""}
      </div>`
    ).join("");
    const applyStepsRaw = (res.steps || []).map((s) => `$ ${s.command}
${s.raw_output || "(\u65E0\u8F93\u51FA)"}`).join("\n----------------------------------------\n");
    const applyStepsLogHtml = applyStepsRaw ? `<details class="raw-fold mt-10"><summary>\u67E5\u770B\u5168\u90E8\u4E0B\u53D1\u6267\u884C\u65E5\u5FD7\uFF08\u5171 ${(res.steps || []).length} \u6761\uFF09</summary>${renderLogPreBlock(applyStepsRaw)}</details>` : "";
    vbox.className = "";
    vbox.innerHTML = `
    <div class="row-gap mb-10">
      <span class="tag ${dry_run ? "" : vr.all_effective ? "tag-ok" : "tag-crit"}">
        ${dry_run ? "\u9884\u6F14\u68C0\u67E5\u5B8C\u6210" : vr.all_effective ? "\u5168\u90E8\u9884\u671F\u914D\u7F6E\u5DF2\u786E\u8BA4\u751F\u6548" : `\u68C0\u51FA ${missing.length} \u9879\u914D\u7F6E\u672A\u751F\u6548`}
      </span>
      ${vr.prompt_uncommitted ? `<span class="tag tag-warn">\u63D0\u793A\u7B26\u542B\u672A\u63D0\u4EA4\u6807\u8BB0 [*...]</span>` : ""}
      <span class="muted">\u5DF2\u751F\u6548 ${effective.length} \u9879 \xB7 \u5EFA\u8BAE\u52A8\u4F5C ${suggs.length} \u9879</span>
    </div>
    ${missHtml}
    ${suggHtml}
    ${effective.length ? `<div class="subcard mt-10"><strong>\u5DF2\u786E\u8BA4\u751F\u6548\u7684\u914D\u7F6E\u9879\uFF1A</strong><div class="mt-6 mono">${effective.map((c) => `<code>${esc(c)}</code>`).join(" ")}</div></div>` : ""}
    ${applyStepsLogHtml}
  `;
    $qsa("[data-append-cmd]", vbox).forEach((btn) => {
      btn.addEventListener("click", () => {
        const cmd = btn.dataset.appendCmd;
        if (!cmd) return;
        $setVal("applyCommandsEditor", $val("applyCommandsEditor").trimEnd() + "\n" + cmd);
        toast(`\u5DF2\u8FFD\u52A0\u5EFA\u8BAE\u751F\u6548\u547D\u4EE4\uFF1A${cmd}`);
      });
    });
    if (!dry_run && res.before_cfg != null && res.after_cfg != null) {
      const diffRes = await api("/api/diff", {
        method: "POST",
        body: JSON.stringify({ before_text: res.before_cfg, after_text: res.after_cfg })
      });
      renderDiffReport(diffRes);
      await refreshBackupsList();
    }
  }
  var HANDOVER_META_KEY = "switchkit_v2_handover_meta";
  function todayDateStr() {
    const d = /* @__PURE__ */ new Date();
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, "0");
    const day = String(d.getDate()).padStart(2, "0");
    return `${y}-${m}-${day}`;
  }
  function loadHandoverMeta() {
    let saved = {};
    try {
      saved = JSON.parse(localStorage.getItem(HANDOVER_META_KEY) || "{}");
    } catch {
    }
    $setVal("hoClientName", saved.client_name || "");
    $setVal("hoContractorName", saved.contractor_name || "");
    $setVal("hoReportHeader", saved.report_header || "");
    $setVal("hoOperator", saved.operator || "");
    $setVal("hoAcceptDate", saved.acceptance_date || todayDateStr());
    $setVal("hoNotes", saved.notes || "");
    $setChecked("hoShowFooterBrand", saved.show_footer_brand !== false);
    if (saved.project_name) {
      $setVal("hoProjectName", saved.project_name);
    }
  }
  function saveHandoverMeta() {
    const meta = {
      project_name: $val("hoProjectName").trim(),
      report_header: $val("hoReportHeader").trim(),
      client_name: $val("hoClientName").trim(),
      contractor_name: $val("hoContractorName").trim(),
      operator: $val("hoOperator").trim(),
      acceptance_date: $val("hoAcceptDate").trim(),
      notes: $val("hoNotes"),
      show_footer_brand: $checked("hoShowFooterBrand")
    };
    try {
      localStorage.setItem(HANDOVER_META_KEY, JSON.stringify(meta));
    } catch {
    }
  }
  function syncHandoverPlanSelect() {
    const sel = $select("hoPlanSelect");
    if (!sel) return;
    const prev = sel.value;
    if (!state.slots.length) {
      sel.innerHTML = `<option value="plans/plan.example.json">\u9ED8\u8BA4\u793A\u4F8B\u65B9\u6848</option>`;
      return;
    }
    sel.innerHTML = state.slots.map((s) => `<option value="${esc(s.file)}">${esc(s.project)} (${esc(s.file)})</option>`).join("");
    if (prev && state.slots.some((s) => s.file === prev)) {
      sel.value = prev;
    } else if (state.activePlanFile && state.slots.some((s) => s.file === state.activePlanFile)) {
      sel.value = state.activePlanFile;
    }
    const projInput = $input("hoProjectName");
    if (projInput && !projInput.value.trim()) {
      const slot = state.slots.find((s) => s.file === sel.value);
      if (slot) projInput.value = slot.project || "";
    }
    refreshHandoverReadyStatus();
  }
  function refreshHandoverReadyStatus() {
    const sel = $select("hoPlanSelect");
    const planPill = document.getElementById("hoPillPlan");
    const hcPill = document.getElementById("hoPillHealth");
    const diffPill = document.getElementById("hoPillDiff");
    if (!planPill || !hcPill || !diffPill) return;
    const slot = state.slots.find((s) => s.file === (sel?.value || state.activePlanFile));
    if (slot) {
      planPill.className = "tag tag-ok";
      planPill.textContent = `\u89C4\u5212\u65B9\u6848\uFF1A${slot.devices} \u53F0\u8BBE\u5907 / ${slot.vlans} VLAN`;
    } else {
      planPill.className = "tag";
      planPill.textContent = "\u89C4\u5212\u65B9\u6848\uFF1A\u5F85\u52A0\u8F7D";
    }
    if (state.lastHealthcheck) {
      hcPill.className = state.lastHealthcheck.overall_status === "critical" ? "tag tag-crit" : "tag tag-ok";
      hcPill.textContent = "\u4F53\u68C0\u6458\u8981\uFF1A\u5DF2\u5C31\u7EEA";
    } else {
      hcPill.className = "tag";
      hcPill.textContent = "\u4F53\u68C0\u6458\u8981\uFF1A\u672A\u91C7\u96C6";
    }
    if (state.lastApply && state.lastApply.before_cfg && state.lastApply.after_cfg) {
      diffPill.className = "tag tag-ok";
      diffPill.textContent = "\u914D\u7F6E\u5BF9\u6BD4\uFF1A\u5DF2\u5C31\u7EEA";
    } else {
      diffPill.className = "tag";
      diffPill.textContent = "\u914D\u7F6E\u5BF9\u6BD4\uFF1A\u672A\u91C7\u96C6";
    }
  }
  function collectHandoverPayload() {
    saveHandoverMeta();
    const planFile = $val("hoPlanSelect") || state.activePlanFile || "plans/plan.example.json";
    return {
      plan_file: planFile,
      project_name: $val("hoProjectName").trim() || null,
      report_header: $val("hoReportHeader").trim() || null,
      client_name: $val("hoClientName").trim() || null,
      contractor_name: $val("hoContractorName").trim() || null,
      operator: $val("hoOperator").trim() || null,
      acceptance_date: $val("hoAcceptDate").trim() || null,
      notes: $val("hoNotes").trim() || null,
      show_footer_brand: $checked("hoShowFooterBrand"),
      before_cfg: state.lastApply?.before_cfg || null,
      after_cfg: state.lastApply?.after_cfg || null,
      verify_report: state.lastApply?.verify_report || null,
      healthcheck_report: state.lastHealthcheck || null,
      discover_report: state.lastDiscover || null,
      include_plan_vlans: $checked("hoIncVlans"),
      include_devices: $checked("hoIncDevices"),
      include_healthcheck: $checked("hoIncHealth"),
      include_diff: $checked("hoIncDiff"),
      include_raw_backups: $checked("hoIncBackups")
    };
  }
  async function previewHandoverReport(openModal = false) {
    refreshHandoverReadyStatus();
    const metaLabel = document.getElementById("hoPreviewMeta");
    metaLabel.textContent = "\u6B63\u5728\u751F\u6210 A4 \u9A8C\u6536\u62A5\u544A\u9884\u89C8...";
    const res = await api("/api/handover/preview", {
      method: "POST",
      body: JSON.stringify(collectHandoverPayload())
    });
    if (!res.ok) {
      metaLabel.textContent = "\u9884\u89C8\u751F\u6210\u5931\u8D25";
      toast(res.error || "\u751F\u6210\u9A8C\u6536\u62A5\u544A\u9884\u89C8\u5931\u8D25", true);
      return;
    }
    state.lastHandoverHtml = res.html || "";
    $frame("handoverPreviewFrame").srcdoc = state.lastHandoverHtml;
    $frame("handoverModalFrame").srcdoc = state.lastHandoverHtml;
    document.getElementById("hoModalTitle").textContent = `${res.project || "\u9879\u76EE"} \u2014 A4 \u7AE3\u5DE5\u9A8C\u6536\u5355\u9884\u89C8`;
    metaLabel.textContent = `\u5DF2\u66F4\u65B0 \xB7 ${res.project || "\u672A\u547D\u540D\u9879\u76EE"}`;
    if (openModal) {
      document.getElementById("handoverPreviewModal").classList.remove("hidden");
    }
  }
  function printHandoverFrame(frameId) {
    const frame = $frame(frameId);
    if (!frame || !frame.srcdoc) {
      toast("\u8BF7\u5148\u751F\u6210 A4 \u9A8C\u6536\u62A5\u544A\u9884\u89C8", true);
      return;
    }
    try {
      frame.contentWindow.focus();
      frame.contentWindow.print();
    } catch (e) {
      toast("\u8C03\u7528\u6253\u5370\u5931\u8D25\uFF1A" + errMsg(e), true);
    }
  }
  async function exportHandoverZip(triggerDownload = true) {
    const payload = collectHandoverPayload();
    const res = await api("/api/export-handover", {
      method: "POST",
      body: JSON.stringify(payload)
    });
    const boxApply = document.getElementById("handoverResultBox");
    const boxHo = document.getElementById("hoExportResultBox");
    if (!res.ok) {
      const errHtml = `<div class="finding-row critical">${esc(res.error || "\u5BFC\u51FA\u4EA4\u4ED8\u5305\u5931\u8D25")}</div>`;
      if (boxHo) boxHo.innerHTML = errHtml;
      if (boxApply) {
        boxApply.classList.remove("hidden");
        boxApply.innerHTML = errHtml;
      }
      toast(res.error || "\u5BFC\u51FA\u4EA4\u4ED8\u5305\u5931\u8D25", true);
      return;
    }
    const okHtml = `
    <div class="finding-row">
      <div class="slot-top">
        <span>\u5DF2\u751F\u6210\u7532\u65B9\u4EA4\u4ED8\u5305\uFF1A<code>${esc(res.file_name)}</code> (${res.size_bytes} bytes)</span>
        <a class="btn btn-primary btn-xs" href="${esc(res.download_url)}" download="${esc(res.file_name)}">\u4E0B\u8F7D ZIP</a>
      </div>
      <div class="muted mt-6">\u5305\u542B ${esc((res.entries || []).length)} \u4E2A\u5F52\u6863\u6587\u4EF6</div>
    </div>
  `;
    if (boxHo) boxHo.innerHTML = okHtml;
    if (boxApply) {
      boxApply.classList.remove("hidden");
      boxApply.innerHTML = okHtml;
    }
    toast(`\u7532\u65B9\u4EA4\u4ED8\u5305\u5DF2\u751F\u6210\uFF1A${res.file_name}`);
    if (triggerDownload && res.download_url) {
      const a = document.createElement("a");
      a.href = res.download_url;
      a.download = res.file_name;
      document.body.appendChild(a);
      a.click();
      a.remove();
    }
  }
  function fillAiFormFromProfile(p, isPreset = false) {
    state.editingProfileId = isPreset ? null : p.id;
    $setVal("aiIdInput", p.id || "");
    $setVal("aiNameInput", p.name || "");
    $setVal("aiProviderInput", p.provider || "custom");
    $setVal("aiBaseUrlInput", p.base_url || "");
    $setVal("aiModelInput", p.model || "");
    $setVal("aiTimeoutInput", p.timeout_sec ?? 30);
    $setChecked("aiAllowEmptyKeyCheck", !!p.allow_empty_key);
    $setChecked("aiClearKeyCheck", false);
    $setVal("aiKeyInput", "");
    const badge = document.getElementById("aiKeyMaskBadge");
    if (!isPreset && p.has_key) {
      badge.className = "tag tag-ok";
      badge.textContent = `\u5DF2\u4FDD\u5B58\u5BC6\u94A5 (${p.key_masked})`;
    } else if (p.allow_empty_key) {
      badge.className = "tag tag-ok";
      badge.textContent = "\u672C\u5730\u514D\u5BC6\u94A5\u6A21\u5F0F";
    } else {
      badge.className = "tag";
      badge.textContent = "\u672A\u914D\u7F6E\u5BC6\u94A5\uFF08\u672C\u5730\u529F\u80FD\u7167\u5E38\u53EF\u7528\uFF09";
    }
  }
  function renderAiSettings() {
    const s = state.aiSettings;
    document.getElementById("aiConfigStatusHint").textContent = s.config_exists ? `\u5F53\u524D\u6FC0\u6D3B\u6A21\u578B\uFF1A${s.active_profile || "-"}` : "\u5C1A\u672A\u914D\u7F6E AI \u63A5\u53E3\uFF08\u672A\u914D\u7F6E\u65F6\u672C\u5730\u529F\u80FD\u7167\u5E38\u53EF\u7528\uFF09";
    const chips = document.getElementById("aiPresetChips");
    chips.innerHTML = (s.presets || []).map((pr) => `<button class="preset-chip" data-preset-id="${esc(pr.id)}">${esc(pr.name)}</button>`).join("");
    $qsa("[data-preset-id]", chips).forEach((btn) => {
      btn.addEventListener("click", () => {
        const pr = (s.presets || []).find((x) => x.id === btn.dataset.presetId);
        if (!pr) return;
        const existing = (s.profiles || []).find((x) => x.id === pr.id);
        fillAiFormFromProfile(existing || pr, !existing);
        toast(`\u5DF2\u586B\u5165\u300C${pr.name}\u300D\u9884\u8BBE\uFF0C\u8BF7\u6309\u9700\u586B\u5199 API Key`);
      });
    });
    const list = document.getElementById("aiProfilesList");
    const profiles = s.profiles || [];
    list.innerHTML = profiles.map((p) => {
      const isAct = p.id === s.active_profile;
      const keyTag = p.has_key ? `<span class="tag tag-ok">${esc(p.key_masked)}</span>` : p.allow_empty_key ? `<span class="tag tag-ok">\u514D\u5BC6\u94A5</span>` : `<span class="tag">\u65E0\u5BC6\u94A5</span>`;
      return `
        <div class="profile-item ${isAct ? "active" : ""}" data-prof-id="${esc(p.id)}">
          <div class="slot-top">
            <span>${esc(p.name)} ${isAct ? "\xB7 \u5F53\u524D\u6FC0\u6D3B" : ""}</span>
            ${keyTag}
          </div>
          <div class="muted mono">${esc(p.model)} \xB7 ${esc(p.timeout_sec)}s</div>
          <div class="muted mono">${esc(p.base_url)}</div>
        </div>
      `;
    }).join("");
    $qsa("[data-prof-id]", list).forEach((el) => {
      el.addEventListener("click", async () => {
        const id = el.dataset.profId;
        const prof = profiles.find((x) => x.id === id);
        if (!prof) return;
        fillAiFormFromProfile(prof, false);
        if (s.config_exists && s.active_profile !== id) {
          const res = await api("/api/settings/ai", {
            method: "POST",
            body: JSON.stringify({ action: "set_active", active_profile: id })
          });
          if (res.ok) {
            state.aiSettings = res;
            renderAiSettings();
            toast(`\u5DF2\u5207\u6362\u5F53\u524D\u6FC0\u6D3B\u6A21\u578B\u4E3A\uFF1A${prof.name}`);
          }
        }
      });
    });
    const current = profiles.find((x) => x.id === s.active_profile) || profiles[0] || (s.presets || [])[0];
    if (current) fillAiFormFromProfile(current, false);
  }
  async function loadAiSettings() {
    const res = await api("/api/settings/ai");
    if (res.ok) {
      state.aiSettings = res;
      renderAiSettings();
    }
  }
  async function saveAiProfile() {
    const id = $val("aiIdInput").trim() || "custom-" + Date.now();
    const rawKey = $val("aiKeyInput").trim();
    const clear_key = $checked("aiClearKeyCheck");
    const profile = {
      id,
      name: $val("aiNameInput").trim() || id,
      provider: $val("aiProviderInput").trim() || "custom",
      base_url: $val("aiBaseUrlInput").trim(),
      model: $val("aiModelInput").trim(),
      timeout_sec: Number($val("aiTimeoutInput")) || 30,
      allow_empty_key: $checked("aiAllowEmptyKeyCheck"),
      clear_key,
      keep_existing_key: !clear_key && rawKey === ""
    };
    if (rawKey !== "") {
      profile.api_key = rawKey;
    }
    const res = await api("/api/settings/ai", {
      method: "POST",
      body: JSON.stringify({
        action: "upsert",
        active_profile: id,
        profile
      })
    });
    if (!res.ok) {
      toast(res.error || "\u4FDD\u5B58 AI \u914D\u7F6E\u5931\u8D25", true);
      return;
    }
    state.aiSettings = res;
    renderAiSettings();
    toast(`\u5DF2\u4FDD\u5B58\u5E76\u542F\u7528\u300C${profile.name}\u300D`);
  }
  async function testAiConnection() {
    const box = document.getElementById("aiTestResultBox");
    box.innerHTML = `<span class="muted">\u6B63\u5728\u6D4B\u8BD5\u6A21\u578B\u63A5\u53E3\u8FDE\u901A\u6027...</span>`;
    const rawKey = $val("aiKeyInput").trim();
    const payload = {
      profile_id: $val("aiIdInput").trim() || null,
      base_url: $val("aiBaseUrlInput").trim(),
      model: $val("aiModelInput").trim(),
      timeout_sec: Number($val("aiTimeoutInput")) || 30,
      allow_empty_key: $checked("aiAllowEmptyKeyCheck")
    };
    if (rawKey !== "") payload.api_key = rawKey;
    const res = await api("/api/ai/test", {
      method: "POST",
      body: JSON.stringify(payload)
    });
    if (res.offline_hint) {
      box.innerHTML = `<div class="finding-row warn"><strong>\u79BB\u7EBF\u6A21\u5F0F\u63D0\u793A\uFF1A</strong>${esc(res.message)}</div>`;
      return;
    }
    if (!res.ok) {
      box.innerHTML = `<div class="finding-row critical"><strong>\u8FDE\u63A5\u672A\u901A\u8FC7\uFF1A</strong>${esc(res.error || "\u8BF7\u6C42\u5931\u8D25")}</div>`;
      return;
    }
    box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">\u8FDE\u63A5\u6210\u529F \xB7 ${res.latency_ms} ms</span> <span class="ml-8 mono">${esc(res.model)}</span> <span class="ml-8">\u56DE\u590D\uFF1A${esc(res.reply_preview)}</span></div>`;
  }
  async function deleteAiProfile() {
    const id = $val("aiIdInput").trim();
    if (!id) return;
    if (!confirm(translateText(`\u786E\u5B9A\u5220\u9664\u5DF2\u4FDD\u5B58\u7684\u6A21\u578B\u914D\u7F6E\u300C${id}\u300D\uFF1F`))) return;
    const res = await api("/api/settings/ai", {
      method: "POST",
      body: JSON.stringify({ action: "delete", profile: { id } })
    });
    if (!res.ok) {
      toast(res.error || "\u5220\u9664\u914D\u7F6E\u5931\u8D25", true);
      return;
    }
    state.aiSettings = res;
    renderAiSettings();
    toast(`\u5DF2\u5220\u9664\u6A21\u578B\u914D\u7F6E ${id}`);
  }
  function riskBadgeHtml(level) {
    if (level === "critical") return `<span class="tag tag-crit">\u9AD8\u5371\u98CE\u9669</span>`;
    if (level === "warn") return `<span class="tag tag-warn">\u98CE\u9669\u63D0\u9192</span>`;
    return `<span class="tag tag-ok">\u9884\u5BA1\u5B89\u5168</span>`;
  }
  function renderSuggestedCommandsHtml(list) {
    return (list || []).map((c) => {
      const reasons = Array.isArray(c.risk_reasons) && c.risk_reasons.length ? `<div class="muted mt-6">\u98CE\u9669\u8BF4\u660E\uFF1A${esc(c.risk_reasons.join("\uFF1B"))}</div>` : "";
      const rowCls = c.risk_level === "critical" ? "critical" : c.risk_level === "warn" ? "warn" : "";
      return `<div class="finding-row ${rowCls}">
        <div class="row-gap">
          <code>${esc(c.command)}</code>
          ${riskBadgeHtml(c.risk_level)}
          <span class="tag tag-warn">\u9700\u4EBA\u5DE5\u786E\u8BA4</span>
          <span class="muted">${esc(c.purpose || "")}</span>
        </div>
        ${reasons}
      </div>`;
    }).join("");
  }
  async function carryCommandsToApply(commandsText, vendorId, sourceLabel) {
    const clean = String(commandsText || "").trim();
    if (!clean) {
      toast("\u6682\u65E0\u53EF\u5E26\u5165\u7684\u547D\u4EE4", true);
      return;
    }
    const applyVendor = $select("applyVendorSelect");
    if (applyVendor && vendorId && state.vendors.some((v) => v.id === vendorId)) {
      applyVendor.value = vendorId;
    }
    $setVal("applyCommandsEditor", clean);
    switchView("apply");
    await runPreflight();
    toast(`\u5DF2\u4ECE${sourceLabel}\u5E26\u5165\u4E0B\u53D1\u533A\u5E76\u5B8C\u6210\u9632\u5931\u8054\u9884\u5BA1\uFF0C\u8BF7\u4EBA\u5DE5\u6838\u5BF9\u540E\u518D\u51B3\u5B9A\u662F\u5426\u4E0B\u53D1`);
  }
  async function runAiPlan() {
    const box = document.getElementById("aiPlanResultBox");
    const requirement = $val("aiPlanReqInput").trim();
    if (!requirement) {
      toast("\u8BF7\u5148\u8F93\u5165\u9879\u76EE\u89C4\u5212\u9700\u6C42\u63CF\u8FF0", true);
      return;
    }
    const basedOnCurrent = $checked("aiPlanBasedOnCurrent");
    const default_vendor = $val("aiPlanVendorSelect") || "huawei_vrp";
    box.innerHTML = `<span class="muted">\u6B63\u5728\u751F\u6210\u89C4\u5212\u8349\u6848...</span>`;
    const res = await api("/api/ai/plan", {
      method: "POST",
      body: JSON.stringify({
        requirement,
        default_vendor,
        current_plan: basedOnCurrent ? state.planObj : null
      })
    });
    if (res.offline_hint) {
      box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
      return;
    }
    if (!res.ok) {
      box.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u751F\u6210\u89C4\u5212\u8349\u6848\u5931\u8D25")}</div>`;
      return;
    }
    state.lastAiPlan = res;
    const p = res.plan || {};
    const vlanCount = Array.isArray(p.vlans) ? p.vlans.length : 0;
    const devCount = Array.isArray(p.devices) ? p.devices.length : 0;
    const linkCount = Array.isArray(p.links) ? p.links.length : 0;
    const changesHtml = (res.changes || []).length ? `<div class="mt-6"><strong>\u8981\u70B9\u6458\u8981\uFF1A</strong>${esc(res.changes.join("\uFF1B"))}</div>` : "";
    const portHtml = (res.port_summary || []).length ? `<div class="muted mt-6">\u7AEF\u53E3/\u4E0A\u8054\uFF1A${esc(res.port_summary.join("\uFF1B"))}</div>` : "";
    box.innerHTML = `
    <div class="subcard">
      <div class="slot-top">
        <strong>\u89C4\u5212\u8349\u6848\uFF1A${esc(p.project || "\u672A\u547D\u540D\u9879\u76EE")}</strong>
        <div class="row-gap">
          <span class="tag tag-ok">${vlanCount} \u4E2A VLAN</span>
          <span class="tag tag-ok">${devCount} \u53F0\u8BBE\u5907</span>
          <span class="tag">${linkCount} \u6761\u94FE\u8DEF</span>
          <button class="btn btn-primary btn-xs" id="applyAiPlanDraftBtn" type="button">\u4E00\u952E\u586B\u5165\u5F53\u524D\u65B9\u6848</button>
        </div>
      </div>
      <div class="mt-6">${esc(res.summary || "")}</div>
      ${changesHtml}
      ${portHtml}
      <div class="muted mt-6">\u70B9\u51FB\u300C\u4E00\u952E\u586B\u5165\u5F53\u524D\u65B9\u6848\u300D\u4EC5\u4F1A\u56DE\u586B\u5230\u5F53\u524D\u8868\u5355\u4E0E JSON \u7F16\u8F91\u533A\uFF0C\u4E0D\u4F1A\u81EA\u52A8\u8986\u76D6\u78C1\u76D8\u6587\u4EF6\u6216\u4E0B\u53D1\u5230\u8BBE\u5907\u3002</div>
    </div>
  `;
    document.getElementById("applyAiPlanDraftBtn").addEventListener("click", () => {
      if (!state.lastAiPlan?.plan) return;
      state.planObj = JSON.parse(JSON.stringify(state.lastAiPlan.plan));
      syncEditorAndVisual();
      if (!state.activePlanFile) {
        document.getElementById("activePlanTitle").textContent = "AI \u89C4\u5212\u8349\u6848\uFF08\u672A\u4FDD\u5B58\uFF09";
        document.getElementById("activePlanBadge").textContent = "\u5F85\u6838\u5BF9\u4FDD\u5B58";
      }
      $btn("savePlanBtn").disabled = false;
      toast("\u89C4\u5212\u8349\u6848\u5DF2\u586B\u5165\u7F16\u8F91\u533A\uFF0C\u8BF7\u6838\u5BF9\u540E\u624B\u52A8\u70B9\u51FB\u300C\u4FDD\u5B58\u65B9\u6848\u300D");
    });
  }
  async function runAiInvestigate() {
    const box = document.getElementById("aiInvResultBox");
    const symptom = $val("aiInvSymptomInput").trim();
    if (!symptom) {
      toast("\u8BF7\u5148\u586B\u5199\u6545\u969C\u73B0\u8C61\u63CF\u8FF0", true);
      return;
    }
    const vendor_id = $val("hcVendorSelect") || "huawei_vrp";
    const max_steps = Number($val("aiInvMaxSteps")) || 3;
    box.className = "";
    box.innerHTML = `<span class="muted">\u6B63\u5728\u5206\u6B65\u6267\u884C\u53EA\u8BFB\u6392\u969C\u67E5\u8BE2...</span>`;
    const res = await api("/api/ai/investigate", {
      method: "POST",
      body: JSON.stringify({
        ...buildTransportPayload(),
        vendor_id,
        symptom,
        max_steps
      })
    });
    if (res.offline_hint) {
      box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
      return;
    }
    if (!res.ok) {
      box.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u81EA\u52A8\u53EA\u8BFB\u6392\u969C\u5931\u8D25")}</div>`;
      return;
    }
    state.lastAiInvestigate = res;
    const stepsHtml = (res.steps || []).map((st) => {
      const cls = st.blocked ? "inv-step inv-step-blocked" : "inv-step";
      const badge = st.blocked ? `<span class="tag tag-crit">\u5DF2\u5B89\u5168\u62E6\u622A</span>` : `<span class="tag tag-ok">\u53EA\u8BFB\u5DF2\u6267\u884C \xB7 ${esc(st.duration_ms ?? 0)} ms</span>`;
      const detail = st.blocked ? `<div class="mt-6">\u62E6\u622A\u539F\u56E0\uFF1A${esc(st.block_reason || "\u975E\u53EA\u8BFB\u547D\u4EE4")}</div>` : `<details class="raw-fold mt-6"><summary>\u67E5\u770B\u8131\u654F\u56DE\u663E\u6458\u8981</summary>${renderLogPreBlock(st.output || "(\u65E0\u8F93\u51FA)")}</details>`;
      return `
        <div class="${cls}">
          <div class="slot-top">
            <div class="row-gap">
              <strong>\u6B65\u9AA4 ${esc(st.step)}</strong>
              <code>${esc(st.command)}</code>
            </div>
            ${badge}
          </div>
          ${st.reason ? `<div class="muted mt-6">\u76EE\u7684\uFF1A${esc(st.reason)}</div>` : ""}
          ${detail}
        </div>
      `;
    }).join("");
    const portsHtml = (res.located_ports || []).length ? `<div class="row-gap mt-6"><span class="muted">\u5B9A\u4F4D\u7AEF\u53E3\uFF1A</span>${res.located_ports.map((p) => `<span class="tag tag-warn mono">${esc(p)}</span>`).join("")}</div>` : "";
    const suggList = res.suggested_commands || [];
    const carryBtnHtml = suggList.length ? `<button class="btn btn-primary btn-xs" id="carryInvCmdsBtn" type="button">\u4E00\u952E\u5E26\u5165\u4E0B\u53D1\u533A\uFF08\u81EA\u52A8\u9884\u5BA1\uFF09</button>` : "";
    box.innerHTML = `
    <div class="subcard">
      <div class="slot-top">
        <strong>\u6700\u7EC8\u8BCA\u65AD\uFF1A${esc(res.summary)}</strong>
        <div class="row-gap">
          ${res.blocked_count > 0 ? `<span class="tag tag-crit">\u5DF2\u62E6\u622A ${esc(res.blocked_count)} \u6761\u975E\u53EA\u8BFB\u63D0\u8BAE</span>` : `<span class="tag tag-ok">\u5168\u7A0B\u53EA\u8BFB\u5B89\u5168</span>`}
          ${carryBtnHtml}
        </div>
      </div>
      <div class="mt-6">\u53EF\u80FD\u6839\u56E0\uFF1A${esc((res.causes || []).join("\uFF1B") || "-")}</div>
      ${portsHtml}
      ${suggList.length ? `<div class="mt-10">${renderSuggestedCommandsHtml(suggList)}</div>` : ""}
      ${(res.next_steps || []).length ? `<div class="muted mt-6">\u540E\u7EED\u5EFA\u8BAE\uFF1A${esc(res.next_steps.join("\uFF1B"))}</div>` : ""}
    </div>
    <div class="mt-10">
      <strong>\u6392\u67E5\u8F68\u8FF9\uFF08\u5171 ${(res.steps || []).length} \u6B65\uFF09</strong>
      ${stepsHtml || `<div class="muted mt-6">\u65E0\u9700\u989D\u5916\u67E5\u8BE2\u5373\u5F97\u51FA\u7ED3\u8BBA\u3002</div>`}
    </div>
  `;
    if (suggList.length) {
      document.getElementById("carryInvCmdsBtn").addEventListener("click", () => {
        const text = suggList.map((c) => c.command).filter(Boolean).join("\n");
        carryCommandsToApply(text, res.vendor_id || vendor_id, "\u53EA\u8BFB\u6392\u969C\u7ED3\u8BBA");
      });
    }
  }
  async function runAiDiagnose() {
    const box = document.getElementById("diagResultBox");
    box.innerHTML = `<span class="muted">\u6B63\u5728\u5206\u6790\u8BBE\u5907\u56DE\u663E...</span>`;
    const vendor_id = $val("diagVendorSelect");
    const management_vlan = Number($val("applyMgmtVlanInput")) || 99;
    const res = await api("/api/ai/diagnose", {
      method: "POST",
      body: JSON.stringify({
        vendor_id,
        management_vlan,
        raw_echo: $val("diagEchoInput"),
        help_output: $val("diagHelpInput"),
        verify_report: state.lastApply?.verify_report || null
      })
    });
    if (res.offline_hint) {
      box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
      return;
    }
    if (!res.ok) {
      box.innerHTML = `<div class="finding-row critical">${esc(res.error || "AI \u8BCA\u65AD\u8BF7\u6C42\u5931\u8D25")}</div>`;
      return;
    }
    state.lastAiDiagnose = res;
    const suggList = res.suggested_commands || [];
    const cmds = renderSuggestedCommandsHtml(suggList);
    const carryBtnHtml = suggList.length ? `<button class="btn btn-primary btn-xs" id="carryDiagCmdsBtn" type="button">\u4E00\u952E\u5E26\u5165\u4E0B\u53D1\u533A\uFF08\u81EA\u52A8\u9884\u5BA1\uFF09</button>` : "";
    box.className = "mt-10";
    box.innerHTML = `
    <div class="subcard">
      <div class="slot-top">
        <strong>\u8BCA\u65AD\u7ED3\u8BBA\uFF1A${esc(res.summary)}</strong>
        ${carryBtnHtml}
      </div>
      <div class="mt-6">\u53EF\u80FD\u6839\u56E0\uFF1A${esc((res.causes || []).join("\uFF1B") || "-")}</div>
      <div class="mt-6">${cmds}</div>
    </div>
  `;
    if (suggList.length) {
      document.getElementById("carryDiagCmdsBtn").addEventListener("click", () => {
        const text = suggList.map((c) => c.command).filter(Boolean).join("\n");
        carryCommandsToApply(text, res.vendor_id || vendor_id, "\u6545\u969C\u8BCA\u65AD");
      });
    }
  }
  async function runAiTranslate() {
    const box = document.getElementById("transResultBox");
    box.innerHTML = `<span class="muted">\u6B63\u5728\u8F6C\u6362\u76EE\u6807\u54C1\u724C\u914D\u7F6E...</span>`;
    const target_vendor = $val("transTargetVendor");
    const res = await api("/api/ai/translate", {
      method: "POST",
      body: JSON.stringify({
        source_vendor: $val("transSourceVendor"),
        target_vendor,
        source_config: $val("transSourceInput")
      })
    });
    if (res.offline_hint) {
      box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
      return;
    }
    if (!res.ok) {
      box.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u914D\u7F6E\u7FFB\u8BD1\u5931\u8D25")}</div>`;
      return;
    }
    state.lastAiTranslate = res;
    const carryBtnHtml = String(res.translated_config || "").trim() ? `<button class="btn btn-primary btn-xs" id="carryTransCmdsBtn" type="button">\u4E00\u952E\u5E26\u5165\u4E0B\u53D1\u533A\uFF08\u81EA\u52A8\u9884\u5BA1\uFF09</button>` : "";
    box.className = "mt-10";
    box.innerHTML = `
    <div class="slot-top mb-10">
      <strong>\u76EE\u6807\u54C1\u724C CLI \u8349\u6848\uFF08${esc(res.target_vendor || target_vendor)}\uFF09</strong>
      ${carryBtnHtml}
    </div>
    <pre class="cli-pre">${esc(res.translated_config)}</pre>
    <div class="muted mt-6">\u8FC1\u79FB\u8BF4\u660E\uFF1A${esc((res.notes || []).join("\uFF1B"))}</div>
  `;
    if (String(res.translated_config || "").trim()) {
      document.getElementById("carryTransCmdsBtn").addEventListener("click", () => {
        carryCommandsToApply(res.translated_config, res.target_vendor || target_vendor, "\u914D\u7F6E\u7FFB\u8BD1");
      });
    }
  }
  async function exportFeedbackZip() {
    const box = document.getElementById("fbResultBox");
    const res = await api("/api/export-feedback", {
      method: "POST",
      body: JSON.stringify({
        vendor_hint: $val("fbVendorHint").trim(),
        model_hint: $val("fbModelHint").trim(),
        issue_note: $val("fbIssueNote").trim(),
        discover_log: state.lastDiscover ? JSON.stringify(state.lastDiscover, null, 2) : null,
        healthcheck_log: state.lastHealthcheck ? JSON.stringify(state.lastHealthcheck, null, 2) : null,
        unapplied_log: state.lastApply ? JSON.stringify(state.lastApply.verify_report, null, 2) : null
      })
    });
    if (!res.ok) {
      box.innerHTML = `<div class="finding-row critical">${esc(res.error || "\u5BFC\u51FA\u8131\u654F\u53CD\u9988\u5305\u5931\u8D25")}</div>`;
      return;
    }
    box.innerHTML = `
    <div class="finding-row">
      <div class="slot-top">
        <span>\u5DF2\u751F\u6210\u8131\u654F\u8BCA\u65AD\u5305\uFF1A<code>${esc(res.file_name)}</code> (${res.size_bytes} bytes)</span>
        <a class="btn btn-primary btn-xs" href="${esc(res.download_url)}" download="${esc(res.file_name)}">\u4E0B\u8F7D\u8131\u654F ZIP</a>
      </div>
    </div>
  `;
    toast(`\u8131\u654F\u8BCA\u65AD\u5305\u5DF2\u751F\u6210\uFF1A${res.file_name}`);
  }
  function updateSourceLabel(id) {
    const map = {
      custom_mirror: "\u81EA\u5B9A\u4E49\u52A0\u901F\u6E90",
      mirror_ghproxy: "\u56FD\u5185\u52A0\u901F\u6E90 (gh-proxy)",
      mirror_ghfast: "\u56FD\u5185\u52A0\u901F\u6E90 (ghfast)",
      github_direct: "GitHub \u76F4\u8FDE"
    };
    return map[id] || id || "\u672A\u77E5\u6E90";
  }
  function renderUpdateSettingsHint() {
    const el = document.getElementById("updateSettingsStatus");
    if (!el) return;
    const src = $val("updateSourceSelect") || "auto";
    const mirror = $val("updateMirrorInput").trim();
    const modeText = src === "github" ? "GitHub \u76F4\u8FDE" : src === "custom" ? `\u81EA\u5B9A\u4E49\u52A0\u901F\u524D\u7F00\uFF08${mirror || "\u672A\u586B\u5199\uFF0C\u5C06\u56DE\u9000 GitHub \u76F4\u8FDE"}\uFF09` : mirror ? `\u81EA\u52A8\uFF08\u81EA\u5B9A\u4E49\u4F18\u5148 \u2192 \u56FD\u5185\u955C\u50CF \u2192 GitHub \u76F4\u8FDE\u515C\u5E95\uFF09` : "\u81EA\u52A8\uFF08\u56FD\u5185\u955C\u50CF\u4F18\u5148 \u2192 GitHub \u76F4\u8FDE\u515C\u5E95\uFF09";
    el.textContent = `\u5F53\u524D\u7B56\u7565\uFF1A${modeText}`;
  }
  async function loadUpdateSettings() {
    const res = await api("/api/settings/update");
    if (!res.ok) return;
    state.updateSettings = {
      source: res.source || "auto",
      custom_mirror_prefix: res.custom_mirror_prefix || ""
    };
    $setVal("updateSourceSelect", state.updateSettings.source);
    $setVal("updateMirrorInput", state.updateSettings.custom_mirror_prefix);
    renderUpdateSettingsHint();
  }
  async function saveUpdateSettings() {
    const source = $val("updateSourceSelect") || "auto";
    const custom_mirror_prefix = $val("updateMirrorInput").trim();
    const res = await api("/api/settings/update", {
      method: "POST",
      body: JSON.stringify({ source, custom_mirror_prefix })
    });
    if (!res.ok) {
      toast(res.error || "\u4FDD\u5B58\u66F4\u65B0\u6E90\u8BBE\u7F6E\u5931\u8D25", true);
      return;
    }
    state.updateSettings = {
      source: res.source,
      custom_mirror_prefix: res.custom_mirror_prefix || ""
    };
    renderUpdateSettingsHint();
    toast("\u66F4\u65B0\u6E90\u8BBE\u7F6E\u5DF2\u4FDD\u5B58\u81F3\u672C\u673A");
  }
  async function checkGithubUpdate() {
    const banner = document.getElementById("updateCheckBanner");
    banner.classList.remove("hidden");
    banner.innerHTML = `<span class="muted">\u6B63\u5728\u591A\u6E90\u987A\u5E8F\u68C0\u67E5\u65B0\u7248\u672C...</span>`;
    const source = $val("updateSourceSelect");
    const mirror = $val("updateMirrorInput").trim();
    const qs = new URLSearchParams();
    if (source) qs.set("source", source);
    if (mirror) qs.set("mirror", mirror);
    const res = await api(`/api/update/check${qs.toString() ? "?" + qs.toString() : ""}`);
    const srcTag = res.source_used ? `<span class="tag">${esc(updateSourceLabel(res.source_used))}</span>` : `<span class="tag">\u79BB\u7EBF\u8DF3\u8FC7</span>`;
    banner.innerHTML = `
    <div class="slot-top">
      <div>
        <strong>\u5F53\u524D\u7248\u672C\uFF1Av${esc(res.current_version || "2.3.0")}</strong>
        <span class="ml-8">${esc(res.message || "")}</span>
      </div>
      <div class="row-gap">
        ${srcTag}
        <span class="tag ${res.has_update ? "tag-warn" : "tag-ok"}">${res.has_update ? `\u53D1\u73B0\u65B0\u7248\u672C ${esc(res.latest_version)}` : res.offline ? "\u5F53\u524D\u79BB\u7EBF" : "\u5DF2\u662F\u6700\u65B0"}</span>
      </div>
    </div>
  `;
  }
  var paletteItems = [];
  var paletteActiveIdx = 0;
  function buildPaletteCatalog() {
    const items = [
      { group: "\u89C6\u56FE", title: "\u5207\u6362\u5230\uFF1A\u65B9\u6848\u4E0E\u69FD\u4F4D", sub: "Alt+1 \xB7 \u9879\u76EE\u89C4\u5212\u4E0E\u591A\u69FD\u4F4D\u7BA1\u7406", run: () => switchView("plans") },
      { group: "\u89C6\u56FE", title: "\u5207\u6362\u5230\uFF1A\u8FDE\u63A5\u4E0E\u6478\u5E95", sub: "Alt+2 \xB7 \u4E32\u53E3 Console / SSH / \u53EA\u8BFB\u6478\u5E95", run: () => switchView("connect") },
      { group: "\u89C6\u56FE", title: "\u5207\u6362\u5230\uFF1A\u53EA\u8BFB\u4E00\u952E\u4F53\u68C0", sub: "Alt+3 \xB7 4 \u5927\u9879\u4F53\u68C0\u4E0E\u5FEB\u6377\u547D\u4EE4\u7247\u6BB5", run: () => switchView("health") },
      { group: "\u89C6\u56FE", title: "\u5207\u6362\u5230\uFF1A\u5B89\u5168\u4E0B\u53D1\u4E0E Diff", sub: "Alt+4 \xB7 \u9632\u5931\u8054\u9884\u5BA1\u3001\u4E0B\u53D1\u6838\u9A8C\u4E0E\u5BF9\u6BD4", run: () => switchView("apply") },
      { group: "\u89C6\u56FE", title: "\u5207\u6362\u5230\uFF1AAI \u52A9\u624B\u4E0E\u8BBE\u7F6E", sub: "Alt+5 \xB7 \u6A21\u578B\u8BBE\u7F6E\u3001\u8BCA\u65AD\u7FFB\u8BD1\u4E0E\u66F4\u65B0\u6E90", run: () => switchView("ai") },
      { group: "\u89C6\u56FE", title: "\u5207\u6362\u5230\uFF1A\u7AE3\u5DE5\u4EA4\u4ED8", sub: "Alt+6 \xB7 A4 \u9A8C\u6536\u62A5\u544A\u9884\u89C8\u4E0E\u4EA4\u4ED8\u5305", run: () => switchView("handover") },
      { group: "\u4E3B\u9898", title: "\u4E3B\u9898\uFF1A\u8DDF\u968F\u7CFB\u7EDF", sub: "\u81EA\u52A8\u8DDF\u968F Windows \u6D45\u8272/\u6DF1\u8272\u8BBE\u7F6E", run: () => setThemePreference("system") },
      { group: "\u4E3B\u9898", title: "\u4E3B\u9898\uFF1A\u62A4\u773C\u6D45\u8272", sub: "\u6696\u7C73\u767D\u67D4\u548C\u6D45\u8272\u4E3B\u9898", run: () => setThemePreference("light") },
      { group: "\u4E3B\u9898", title: "\u4E3B\u9898\uFF1A\u67D4\u548C\u6DF1\u8272", sub: "\u4F4E\u7729\u5149\u6DF1\u8272\u4E3B\u9898", run: () => setThemePreference("dark") },
      {
        group: "\u663E\u793A",
        title: state.logHighlight ? "\u65E5\u5FD7\u663E\u793A\uFF1A\u5207\u6362\u4E3A\u7EAF\u6587\u672C" : "\u65E5\u5FD7\u663E\u793A\uFF1A\u5F00\u542F\u5173\u952E\u5B57\u9AD8\u4EAE",
        sub: "\u4E0D\u5F71\u54CD\u590D\u5236\u4E0E\u5BFC\u51FA\u539F\u59CB\u7EAF\u6587\u672C",
        run: () => applyLogHighlightMode(!state.logHighlight)
      }
    ];
    const curVendor = $val("hcVendorSelect") || "huawei_vrp";
    getSnippetsForVendor(curVendor).forEach((s) => {
      items.push({
        group: "\u5F53\u524D\u5382\u5546\u7247\u6BB5",
        title: `${s.label}`,
        sub: `${curVendor} \xB7 ${s.command}\uFF08\u56DE\u8F66\u590D\u5236\uFF09`,
        run: () => copyPlainText(s.command, `\u5DF2\u590D\u5236\u547D\u4EE4\uFF1A${s.command}`)
      });
    });
    const vendorIds = Object.keys(BUILTIN_SNIPPETS);
    vendorIds.forEach((vid) => {
      const vObj = state.vendors.find((v) => v.id === vid);
      const vName = vObj ? vObj.name : vid;
      BUILTIN_SNIPPETS[vid].forEach((s) => {
        items.push({
          group: "\u901F\u67E5",
          title: `${vName} \xB7 ${s.label}`,
          sub: s.command,
          run: () => copyPlainText(s.command, `\u5DF2\u590D\u5236 ${vName} \u547D\u4EE4\uFF1A${s.command}`)
        });
      });
      if (vObj?.commands?.save_config) {
        const saveCmd = vObj.commands.save_config;
        items.push({
          group: "\u901F\u67E5",
          title: `${vName} \xB7 \u4FDD\u5B58\u914D\u7F6E`,
          sub: saveCmd,
          run: () => copyPlainText(saveCmd, `\u5DF2\u590D\u5236\u4FDD\u5B58\u547D\u4EE4\uFF1A${saveCmd}`)
        });
      }
    });
    return items;
  }
  function renderPaletteList() {
    const listEl = document.getElementById("cmdPaletteList");
    if (!listEl) return;
    const query = $val("cmdPaletteInput").trim().toLowerCase();
    const tokens = query ? query.split(/\s+/).filter(Boolean) : [];
    const all = buildPaletteCatalog();
    const displayItem = (it) => ({
      ...it,
      group: translateText(it.group),
      title: translateText(it.title),
      sub: translateText(it.sub)
    });
    paletteItems = all.map((it) => ({ it, shown: displayItem(it) })).filter(({ it, shown }) => {
      if (!tokens.length) return true;
      const enText = (v) => translateTextEn(String(v ?? ""));
      const hay = [it.group, it.title, it.sub, shown.group, shown.title, shown.sub, enText(it.group), enText(it.title), enText(it.sub)].join(" ").toLowerCase();
      return tokens.every((t2) => hay.includes(t2));
    }).map(({ shown }) => shown).slice(0, 40);
    if (paletteActiveIdx >= paletteItems.length) paletteActiveIdx = 0;
    if (!paletteItems.length) {
      listEl.innerHTML = `<div class="empty-box">\u672A\u627E\u5230\u5339\u914D\u7684\u89C6\u56FE\u3001\u4E3B\u9898\u6216\u547D\u4EE4</div>`;
      return;
    }
    listEl.innerHTML = paletteItems.map(
      (it, idx) => `
      <button type="button" class="cmd-palette-item ${idx === paletteActiveIdx ? "active" : ""}" data-pal-idx="${idx}">
        <div class="cmd-palette-main">
          <span class="cmd-palette-title">${esc(it.title)}</span>
          <span class="cmd-palette-sub mono">${esc(it.sub)}</span>
        </div>
        <span class="tag">${esc(it.group)}</span>
      </button>`
    ).join("");
    $qsa("[data-pal-idx]", listEl).forEach((btn) => {
      btn.addEventListener("click", () => {
        const item = paletteItems[Number(btn.dataset.palIdx)];
        closeCommandPalette();
        if (item) item.run();
      });
    });
    const activeEl = listEl.querySelector(".cmd-palette-item.active");
    if (activeEl) activeEl.scrollIntoView({ block: "nearest" });
  }
  function openCommandPalette() {
    const modal = document.getElementById("cmdPaletteModal");
    const inp = $input("cmdPaletteInput");
    if (!modal || !inp) return;
    paletteActiveIdx = 0;
    inp.value = "";
    modal.classList.remove("hidden");
    renderPaletteList();
    setTimeout(() => inp.focus(), 10);
  }
  function closeCommandPalette() {
    document.getElementById("cmdPaletteModal")?.classList.add("hidden");
  }
  function bindEvents() {
    $qsa(".nav-item[data-view]").forEach((btn) => {
      btn.addEventListener("click", () => switchView(btn.dataset.view));
    });
    window.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        const modal = document.getElementById("cmdPaletteModal");
        if (modal && modal.classList.contains("hidden")) {
          openCommandPalette();
        } else {
          closeCommandPalette();
        }
        return;
      }
      if (e.altKey && ["1", "2", "3", "4", "5", "6"].includes(e.key)) {
        const map = ["plans", "connect", "health", "apply", "ai", "handover"];
        switchView(map[Number(e.key) - 1]);
      }
      if (e.key === "Escape") {
        document.getElementById("handoverPreviewModal")?.classList.add("hidden");
        closeCommandPalette();
      }
    });
    document.getElementById("cmdPaletteTriggerBtn").addEventListener("click", openCommandPalette);
    document.getElementById("cmdPaletteMobileBtn")?.addEventListener("click", openCommandPalette);
    document.getElementById("cmdPaletteModal").addEventListener("click", (e) => {
      if (e.target?.id === "cmdPaletteModal") closeCommandPalette();
    });
    document.getElementById("cmdPaletteInput").addEventListener("input", () => {
      paletteActiveIdx = 0;
      renderPaletteList();
    });
    document.getElementById("cmdPaletteInput").addEventListener("keydown", (e) => {
      if (!paletteItems.length) return;
      if (e.key === "ArrowDown") {
        e.preventDefault();
        paletteActiveIdx = (paletteActiveIdx + 1) % paletteItems.length;
        renderPaletteList();
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        paletteActiveIdx = (paletteActiveIdx - 1 + paletteItems.length) % paletteItems.length;
        renderPaletteList();
      } else if (e.key === "Enter") {
        e.preventDefault();
        const item = paletteItems[paletteActiveIdx];
        closeCommandPalette();
        if (item) item.run();
      }
    });
    document.getElementById("hcVendorSelect").addEventListener("change", renderSnippetsBar2);
    document.getElementById("addSnippetBtn").addEventListener("click", addCustomSnippet2);
    $qsa(".seg-btn[data-theme-pref]").forEach((btn) => {
      btn.addEventListener("click", () => setThemePreference(btn.dataset.themePref));
    });
    $qsa("[data-lang-pref]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const target = btn.dataset.langPref === "en" ? "en" : "zh-CN";
        if (state.lang === target) return;
        applyLanguage(target, true);
      });
    });
    document.getElementById("connPillBtn")?.addEventListener("click", () => switchView("connect"));
    document.getElementById("quickHandoverBtn")?.addEventListener("click", () => switchView("handover"));
    document.getElementById("openBrowserBtn").addEventListener("click", async () => {
      const r = await api("/api/open-browser", { method: "POST" });
      toast(r.ok ? `\u5DF2\u5728\u7CFB\u7EDF\u6D4F\u89C8\u5668\u6253\u5F00 ${r.url}` : r.error || "\u6253\u5F00\u6D4F\u89C8\u5668\u5931\u8D25", !r.ok);
    });
    document.getElementById("globalRefreshBtn").addEventListener("click", async () => {
      await Promise.all([loadHealth(), loadVendors(), loadPlans(true), loadSerialPorts(), refreshBackupsList()]);
      toast("\u672C\u5730\u72B6\u6001\u5DF2\u5237\u65B0");
    });
    $qsa("#planEditModeTabs .sub-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        document.querySelectorAll("#planEditModeTabs .sub-tab").forEach((t2) => t2.classList.remove("active"));
        tab.classList.add("active");
        const mode = tab.dataset.planTab;
        document.getElementById("planPaneVisual").classList.toggle("active", mode === "visual");
        document.getElementById("planPaneJson").classList.toggle("active", mode === "json");
        document.getElementById("planPaneVendors").classList.toggle("active", mode === "vendors");
        if (mode === "visual") {
          try {
            state.planObj = JSON.parse($val("planJsonEditor"));
            syncVisualFromPlanObj();
          } catch {
          }
        }
      });
    });
    ["pfProject", "pfSite", "pfMgmtVlan", "pfUpdated"].forEach((id) => {
      document.getElementById(id).addEventListener("input", pullPlanObjFromVisual);
    });
    document.getElementById("addVlanRowBtn").addEventListener("click", () => {
      if (!state.planObj) state.planObj = { vlans: [], devices: [] };
      if (!Array.isArray(state.planObj.vlans)) state.planObj.vlans = [];
      state.planObj.vlans.push({ id: 100, name: "NEW_VLAN", subnet: "192.168.100.0/24", gateway: "192.168.100.1", note: "" });
      syncEditorAndVisual();
    });
    document.getElementById("addDeviceRowBtn").addEventListener("click", () => {
      if (!state.planObj) state.planObj = { vlans: [], devices: [] };
      if (!Array.isArray(state.planObj.devices)) state.planObj.devices = [];
      state.planObj.devices.push({
        id: "sw-" + (state.planObj.devices.length + 1),
        hostname: "ACC-SW-" + (state.planObj.devices.length + 1),
        role: "access",
        vendor: "huawei_vrp",
        model: "S5735",
        mgmt_ip: "192.168.99.20",
        baud: 9600
      });
      syncEditorAndVisual();
    });
    document.getElementById("savePlanBtn").addEventListener("click", async () => {
      if (!state.activePlanFile) return;
      const text = $val("planJsonEditor");
      const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: state.activePlanFile, text }) });
      if (!res.ok) {
        toast(res.error || "\u4FDD\u5B58\u65B9\u6848\u5931\u8D25", true);
        return;
      }
      try {
        state.planObj = JSON.parse(text);
        syncVisualFromPlanObj();
      } catch {
      }
      await Promise.all([loadHealth(), loadPlans(true)]);
      toast(`\u5DF2\u4FDD\u5B58\u65B9\u6848 ${res.file}`);
    });
    document.getElementById("createPlanBtn").addEventListener("click", async () => {
      let name = $val("newPlanNameInput").trim();
      if (!name) {
        toast("\u8BF7\u5148\u8F93\u5165\u65B0\u65B9\u6848\u6587\u4EF6\u540D", true);
        return;
      }
      if (!name.toLowerCase().endsWith(".json")) name += ".json";
      const plan = {
        project: name.replace(/\.json$/i, ""),
        site: "\u65B0\u5EFA\u5F31\u7535\u95F4",
        updated: (/* @__PURE__ */ new Date()).toISOString().slice(0, 10),
        management_vlan: 99,
        vlans: [{ id: 10, name: "OFFICE", subnet: "192.168.10.0/24", gateway: "192.168.10.1", note: "\u529E\u516C\u7F51" }],
        devices: [],
        links: []
      };
      const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: name, plan }) });
      if (!res.ok) {
        toast(res.error || "\u65B0\u5EFA\u5931\u8D25", true);
        return;
      }
      $setVal("newPlanNameInput", "");
      state.activePlanFile = res.file;
      await Promise.all([loadHealth(), loadPlans(true)]);
      await openPlanFile(res.file);
      toast(`\u5DF2\u521B\u5EFA\u5E76\u6253\u5F00 ${res.file}`);
    });
    document.getElementById("deletePlanBtn").addEventListener("click", async () => {
      if (!state.activePlanFile) return;
      if (!confirm(translateText(`\u786E\u5B9A\u5220\u9664\u65B9\u6848\u69FD\u4F4D ${state.activePlanFile} \uFF1F`))) return;
      const res = await api("/api/plan/delete", { method: "POST", body: JSON.stringify({ file: state.activePlanFile }) });
      if (!res.ok) {
        toast(res.error || "\u5220\u9664\u5931\u8D25", true);
        return;
      }
      state.activePlanFile = null;
      await Promise.all([loadHealth(), loadPlans(false)]);
      toast(`\u5DF2\u5220\u9664 ${res.file}`);
    });
    document.getElementById("exportPlanJsonBtn").addEventListener("click", () => {
      const text = $val("planJsonEditor");
      if (!text) return;
      const blob = new Blob([text], { type: "application/json;charset=utf-8" });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = (state.activePlanFile || "plan.json").split("/").pop();
      a.click();
      URL.revokeObjectURL(a.href);
    });
    async function importFileObj(file) {
      if (!file) return;
      const text = await file.text();
      const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: file.name, text }) });
      if (!res.ok) {
        toast(res.error || "\u5BFC\u5165 JSON \u5931\u8D25", true);
        return;
      }
      state.activePlanFile = res.file;
      await Promise.all([loadHealth(), loadPlans(true)]);
      await openPlanFile(res.file);
      toast(`\u5DF2\u5BFC\u5165\u65B9\u6848\u69FD\u4F4D ${res.file}`);
    }
    document.getElementById("importPlanFileInput").addEventListener("change", (e) => {
      const inp = e.target;
      importFileObj(inp.files?.[0]);
      inp.value = "";
    });
    const dz = document.getElementById("planDropZone");
    dz.addEventListener("dragover", (e) => {
      e.preventDefault();
      dz.classList.add("dragover");
    });
    dz.addEventListener("dragleave", () => dz.classList.remove("dragover"));
    dz.addEventListener("drop", (e) => {
      e.preventDefault();
      dz.classList.remove("dragover");
      importFileObj(e.dataTransfer?.files?.[0]);
    });
    $qsa("#transportKindTabs .sub-tab").forEach((b) => {
      b.addEventListener("click", () => setTransportKind(b.dataset.transport));
    });
    ["mockScenarioSelect", "serialPortSelect", "serialBaudSelect", "sshHostInput"].forEach((id) => {
      document.getElementById(id).addEventListener("change", refreshConnSummaryPill);
      document.getElementById(id).addEventListener("input", refreshConnSummaryPill);
    });
    document.getElementById("quickMockToggleBtn")?.addEventListener("click", () => {
      setTransportKind("mock");
      toast("\u5DF2\u5207\u6362\u81F3\u79BB\u7EBF\u6F14\u793A\u6A21\u5F0F");
    });
    document.getElementById("refreshPortsBtn").addEventListener("click", loadSerialPorts);
    document.getElementById("runProbeBtn").addEventListener("click", runProbe);
    document.getElementById("runDiscoverBtn").addEventListener("click", () => runDiscover(null));
    document.getElementById("testGuardrailBlockBtn").addEventListener("click", () => runDiscover("system-view"));
    document.getElementById("runHealthcheckBtn").addEventListener("click", runHealthcheck);
    document.getElementById("fillSampleMacBtn").addEventListener("click", () => {
      $setVal("hcKeywordInput", "00:E0:FC:12:34:56");
    });
    document.getElementById("tplHuaweiUncommittedBtn").addEventListener("click", () => {
      setTransportKind("mock");
      $setVal("mockScenarioSelect", "huawei_two_phase");
      refreshConnSummaryPill();
      $setVal("applyVendorSelect", "huawei_vrp");
      $setChecked("applyAutoActivateCheck", false);
      $setVal("applyCommandsEditor", [
        "system-view",
        "vlan 200",
        "traffic-policy TP-OFFICE inbound"
      ].join("\n"));
      toast("\u5DF2\u586B\u5165\u534E\u4E3A\u4E24\u9636\u6BB5\u672A\u63D0\u4EA4 + \u7B56\u7565\u672A\u751F\u6548\u6F14\u793A\u547D\u4EE4");
    });
    document.getElementById("tplCiscoLockoutBtn").addEventListener("click", () => {
      $setVal("applyVendorSelect", "cisco_ios");
      $setVal("applyMgmtVlanInput", "99");
      $setVal("applyCommandsEditor", [
        "configure terminal",
        "interface GigabitEthernet1/0/24",
        "switchport trunk allowed vlan 10,20",
        "interface Vlan99",
        "shutdown"
      ].join("\n"));
      runPreflight();
    });
    document.getElementById("runPreflightBtn").addEventListener("click", runPreflight);
    document.getElementById("runDryRunBtn").addEventListener("click", () => runApply(true));
    document.getElementById("runLiveApplyBtn").addEventListener("click", () => runApply(false));
    document.getElementById("refreshBackupsBtn").addEventListener("click", refreshBackupsList);
    document.getElementById("compareBackupsBtn").addEventListener("click", async () => {
      const before_file = $val("backupBeforeSelect");
      const after_file = $val("backupAfterSelect");
      if (!before_file || !after_file) {
        toast("\u8BF7\u5148\u5728\u4E0B\u62C9\u6846\u9009\u62E9\u4E24\u4E2A\u8981\u5BF9\u6BD4\u7684\u5FEB\u7167\u6587\u4EF6", true);
        return;
      }
      const res = await api("/api/diff", { method: "POST", body: JSON.stringify({ before_file, after_file }) });
      renderDiffReport(res);
    });
    document.getElementById("exportHandoverBtn").addEventListener("click", () => switchView("handover"));
    document.getElementById("hoPlanSelect").addEventListener("change", () => {
      const slot = state.slots.find((s) => s.file === $val("hoPlanSelect"));
      if (slot) {
        $setVal("hoProjectName", slot.project || "");
      }
      refreshHandoverReadyStatus();
      previewHandoverReport(false);
    });
    ["hoProjectName", "hoReportHeader", "hoClientName", "hoContractorName", "hoOperator", "hoAcceptDate", "hoNotes"].forEach((id) => {
      document.getElementById(id).addEventListener("input", saveHandoverMeta);
      document.getElementById(id).addEventListener("change", saveHandoverMeta);
    });
    document.getElementById("hoShowFooterBrand").addEventListener("change", () => {
      saveHandoverMeta();
      previewHandoverReport(false);
    });
    document.getElementById("previewHandoverBtn").addEventListener("click", () => previewHandoverReport(false));
    document.getElementById("downloadHandoverZipBtn").addEventListener("click", () => exportHandoverZip(true));
    document.getElementById("hoPrintInlineBtn").addEventListener("click", async () => {
      if (!state.lastHandoverHtml) await previewHandoverReport(false);
      printHandoverFrame("handoverPreviewFrame");
    });
    document.getElementById("hoOpenModalBtn").addEventListener("click", () => previewHandoverReport(true));
    document.getElementById("hoModalPrintBtn").addEventListener("click", () => printHandoverFrame("handoverModalFrame"));
    document.getElementById("hoModalCloseBtn").addEventListener("click", () => {
      document.getElementById("handoverPreviewModal").classList.add("hidden");
    });
    document.getElementById("handoverPreviewModal").addEventListener("click", (e) => {
      const target = e.target;
      if (target.id === "handoverPreviewModal") {
        target.classList.add("hidden");
      }
    });
    document.getElementById("sendToAiDiagnoseBtn").addEventListener("click", () => {
      if (state.lastApply) {
        $setVal("diagVendorSelect", state.lastApply.vendor_id || "huawei_vrp");
        const echoes = (state.lastApply.steps || []).map((s) => `$ ${s.command}
${s.raw_output}`).join("\n---\n");
        $setVal("diagEchoInput", echoes);
      }
      switchView("ai");
      toast("\u5DF2\u5C06\u8BBE\u5907\u56DE\u663E\u5E26\u5165 AI \u8BCA\u65AD\u9762\u677F");
    });
    document.getElementById("newCustomProfileBtn").addEventListener("click", () => {
      fillAiFormFromProfile(
        {
          id: "custom-" + Math.floor(Date.now() / 1e3),
          name: "\u81EA\u5B9A\u4E49 OpenAI \u517C\u5BB9\u7F51\u5173",
          provider: "custom",
          base_url: "https://api.example.com/v1",
          model: "custom-model-id",
          timeout_sec: 30,
          allow_empty_key: false
        },
        true
      );
    });
    document.getElementById("saveAiProfileBtn").addEventListener("click", saveAiProfile);
    document.getElementById("testAiConnBtn").addEventListener("click", testAiConnection);
    document.getElementById("deleteAiProfileBtn").addEventListener("click", deleteAiProfile);
    document.getElementById("fillSamplePlanReqBtn").addEventListener("click", () => {
      $setVal(
        "aiPlanReqInput",
        "\u89C4\u5212 B \u680B 3 \u5C42\u5F31\u7535\u95F4\uFF1A\u529E\u516C\u7F51 VLAN 10\uFF08192.168.10.0/24\uFF09\u3001\u76D1\u63A7\u7F51 VLAN 20\uFF08192.168.20.0/24\uFF09\u3001\u8BBF\u5BA2 Wi-Fi VLAN 30\uFF08192.168.30.0/24\uFF09\u3001\u7BA1\u7406\u7F51 VLAN 99\uFF08192.168.99.0/24\uFF09\uFF1B1 \u53F0\u534E\u4E3A\u6838\u5FC3\u4EA4\u6362\u673A CORE-B3\uFF0C2 \u53F0\u63A5\u5165\u4EA4\u6362\u673A ACC-B3-1/2\uFF0C\u4E0A\u8054 Trunk \u653E\u884C\u5168\u90E8\u4E1A\u52A1\u548C\u7BA1\u7406 VLAN\u3002"
      );
    });
    document.getElementById("runAiPlanBtn").addEventListener("click", runAiPlan);
    document.getElementById("fillSampleInvBtn").addEventListener("click", () => {
      $setVal(
        "aiInvSymptomInput",
        "3 \u697C\u76D1\u63A7\u753B\u9762\u5361\u987F\u3001\u90E8\u5206\u6444\u50CF\u5934\u65F6\u901A\u65F6\u65AD\uFF0C\u8BF7\u6392\u67E5\u7AEF\u53E3\u9519\u5305\u3001PoE \u4F9B\u7535\u4E0E\u751F\u6210\u6811\u963B\u585E\u60C5\u51B5\u3002"
      );
    });
    document.getElementById("runAiInvestigateBtn").addEventListener("click", runAiInvestigate);
    document.getElementById("runAiDiagnoseBtn").addEventListener("click", runAiDiagnose);
    document.getElementById("runAiTranslateBtn").addEventListener("click", runAiTranslate);
    document.getElementById("runExportFeedbackBtn").addEventListener("click", exportFeedbackZip);
    document.getElementById("exportFeedbackModalBtn")?.addEventListener("click", () => {
      document.getElementById("feedbackSection")?.scrollIntoView({ behavior: "smooth" });
    });
    document.getElementById("checkUpdateBtn")?.addEventListener("click", checkGithubUpdate);
    document.getElementById("checkUpdateSettingsBtn").addEventListener("click", () => {
      checkGithubUpdate();
      document.getElementById("updateCheckBanner")?.scrollIntoView({ behavior: "smooth", block: "nearest" });
    });
    document.getElementById("saveUpdateSettingsBtn").addEventListener("click", saveUpdateSettings);
    document.getElementById("updateSourceSelect").addEventListener("change", renderUpdateSettingsHint);
    document.getElementById("updateMirrorInput").addEventListener("input", renderUpdateSettingsHint);
    const bindClick = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener("click", fn);
    };
    bindClick("downloadImportTemplateBtn", downloadTemplateXlsx);
    bindClick("chooseTabularFilesBtn", openImportFilePicker);
    bindClick("cancelImportPreviewBtn", resetImportPreview);
    bindClick("applyImportToNewSlotBtn", applyImportToNewSlot);
    bindClick("applyImportToCurrentPlanBtn", applyImportMergeToCurrent);
    const tabularInput = document.getElementById("importTabularFileInput");
    if (tabularInput) {
      tabularInput.addEventListener("change", async (e) => {
        const inp = e.target;
        const files = Array.from(inp.files || []);
        inp.value = "";
        await handleTabularFiles(files);
      });
    }
    const cfgImportInput = document.getElementById("deviceCfgImportInput");
    if (cfgImportInput) {
      cfgImportInput.addEventListener("change", async (e) => {
        const inp = e.target;
        const file = inp.files?.[0];
        inp.value = "";
        await importDeviceConfigFile(file);
      });
    }
    bindClick("exportCollectedCfgBtn", async () => {
      const collected = currentCollectedConfig();
      if (!collected) {
        toast("\u5C1A\u672A\u91C7\u96C6\u5230\u8BBE\u5907\u8FD0\u884C\u914D\u7F6E\uFF0C\u8BF7\u5148\u5728\u300C\u8FDE\u63A5\u4E0E\u6478\u5E95\u300D\u6267\u884C\u53EA\u8BFB\u6478\u5E95\uFF0C\u6216\u5148\u5B8C\u6210\u4E00\u6B21\u9884\u6F14/\u4E0B\u53D1", true);
        return;
      }
      const typedName = $val("deviceCfgExportName").trim();
      await exportDeviceConfigFrom(collected.content, typedName || collected.name, "\u91C7\u96C6\u914D\u7F6E");
    });
    bindClick("exportApplyCmdsBtn", async () => {
      const cmds = getApplyCommandsList().join("\n");
      const typedName = $val("deviceCfgExportName").trim() || "commands";
      await exportDeviceConfigFrom(cmds, typedName, "\u547D\u4EE4\u811A\u672C");
    });
    bindClick("exportPortableSettingsBtn", exportPortableSettings);
    const portableInput = document.getElementById("importPortableSettingsInput");
    if (portableInput) {
      portableInput.addEventListener("change", async (e) => {
        const inp = e.target;
        const file = inp.files?.[0];
        inp.value = "";
        await importPortableSettingsFile(file);
      });
    }
  }
  (async function init() {
    setOnLanguageChange(rerenderForLanguage);
    initThemeWatcher();
    bindLogToolbarEvents();
    setThemePreference(localStorage.getItem("switchkit_v2_theme_pref") || "system");
    applyLanguage(state.lang, false);
    loadHandoverMeta();
    bindEvents();
    refreshConnSummaryPill();
    renderSnippetsBar2();
    try {
      await Promise.all([
        loadHealth(),
        loadVendors(),
        loadPlans(false),
        loadSerialPorts(),
        refreshBackupsList(),
        loadAiSettings(),
        loadUpdateSettings()
      ]);
    } catch (e) {
      toast("\u521D\u59CB\u5316\u8FDE\u63A5\u672C\u5730\u670D\u52A1\u5F02\u5E38\uFF1A" + errMsg(e), true);
    }
  })();
})();

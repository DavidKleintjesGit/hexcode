/**
 * The wands to choose from. Each is drawn lying down with its tip at x=0 and its pommel near x=200,
 * centred on y=0, and painted with the gradients in [`wandGradients`].
 */
export type WandKey =
    | 'moon'
    | 'lava'
    | 'snake'
    | 'skull'
    | 'storm'
    | 'claw'
    | 'bone'
    | 'crystal'
    | 'druid'
    | 'halo'
    | 'thorn'
    | 'antler'
    | 'spiral'
    | 'rune'
    | 'forged';

/** How a wand's stroke looks while it is drawn: a line that fades from one colour to another. */
export interface WandTrail {
    width: number;
    from: [number, number, number];
    to: [number, number, number];
    glow: number;
    /** How long a stretch of the stroke stays visible, in milliseconds. */
    life: number;
    taper?: boolean;
    chisel?: boolean;
    dash?: boolean;
    jag?: boolean;
}

export interface WandDesign {
    name: string;
    description: string;
    accent: string;
    staff: string;
    /** The first wands are drawn thin and stretched to their width. */
    slim: boolean;
    trail: WandTrail;
    panel: { background: string; border: string; ink: string; icon: string; heading: string; mono: boolean };
}

export const defaultWand: WandKey = 'claw';

export const wandDesigns: Record<WandKey, WandDesign> = {
    moon: {
        name: 'Maansikkel',
        description:
            'Een zilveren maansikkel houdt een parel vast, op een schacht van witte berk met zilveren banden. Spoor: bleek maanlicht.',
        accent: '#c8d2ea',
        staff: '<path d="M4,-11 A12.5,12.5 0 1,0 4,11 A10,10 0 1,1 4,-11Z" fill="url(#gSilver)"/><circle cx="9" cy="0" r="4.6" fill="url(#gPearl)"/><ellipse cx="7.6" cy="-1.6" rx="1.4" ry=".9" fill="#fff" fill-opacity=".8"/><path d="M24,-3 L33,-3.6 L33,3.6 L24,3Z" fill="url(#gSilver)"/><rect x="32" y="-5" width="6" height="10" rx="1.5" fill="url(#gSilver)"/><path d="M38,-3 L136,-4.1 L136,4.1 L38,3 Z" fill="url(#gBirch)"/><path d="M52,-2.8 h4 M66,1.8 h6 M83,-2.4 h3 M97,2.2 h5 M112,-3 h6 M124,1.6 h4" stroke="#2b2a28" stroke-width="1.2" stroke-linecap="round"/><rect x="135" y="-5.4" width="4" height="10.8" rx="1" fill="url(#gSilver)"/><path d="M139,-5.2 L182,-5 L182,5 L139,5.2Z" fill="url(#gSlate)"/><rect x="160" y="-5.2" width="2.5" height="10.4" fill="url(#gSilver)"/><rect x="181" y="-6" width="4" height="12" rx="1.2" fill="url(#gSilver)"/><path d="M185,-5 C196,-6 201,-2 201,0 C201,2 196,6 185,5Z" fill="url(#gSilver)"/>',
        slim: false,
        trail: { width: 2.4, from: [235, 240, 255], to: [120, 130, 165], glow: 0, life: 850, taper: true },
        panel: {
            background: '#12151d',
            border: '#3b4660',
            ink: '#eef1f8',
            icon: '#d4dcf0',
            heading: '#c8d2ea',
            mono: false,
        },
    },
    lava: {
        name: 'Lavasteen',
        description: 'Zwart basalt met gloeiende barsten en een kop van ruwe lavasteen. Spoor: dikke lava die stolt.',
        accent: '#ff6a1a',
        staff: '<path d="M1,-3 L5,-9 L13,-11 L20,-7 L22,0 L20,7 L12,11 L4,8 L0,3Z" fill="#1d1613"/><path d="M5,-6 L10,-2 L8,3 L13,7 M10,-2 L17,-5 M8,3 L3,4 M17,-5 L20,1" stroke="#ff6a1a" stroke-width="1.4" fill="none" stroke-linejoin="round"/><path d="M5,-6 L10,-2 L8,3 L13,7 M10,-2 L17,-5" stroke="#ffd08a" stroke-width=".5" fill="none"/><rect x="20" y="-6" width="8" height="12" rx="2" fill="url(#gIron)"/><path d="M28,-3.4 L134,-4.4 L134,4.4 L28,3.4 Z" fill="url(#gBasalt)"/><path d="M34,-1 L46,1.5 L58,-1.8 L70,1 L82,-2 L96,1.2 L110,-1.5 L124,1.8 L134,-.5" stroke="#ff6a1a" stroke-width="1.1" fill="none" stroke-linejoin="round"/><path d="M134,-5.6 L182,-5.4 L182,5.4 L134,5.6Z" fill="url(#gLeather)"/><path d="M137,-5.5 l3.5,11 M143.5,-5.5 l3.5,11 M150,-5.5 l3.5,11 M156.5,-5.5 l3.5,11 M163,-5.5 l3.5,11 M169.5,-5.5 l3.5,11 M176,-5.5 l3.5,11" stroke="#0e0806" stroke-width="1"/><path d="M181,-6.5 L190,-8 L199,-4 L202,1 L197,7 L188,7.5 L181,6.5Z" fill="#1d1613"/><path d="M188,-5 L193,0 L190,4" stroke="#ff6a1a" stroke-width="1" fill="none"/>',
        slim: false,
        trail: { width: 4, from: [255, 160, 60], to: [70, 20, 10], glow: 4, life: 1000 },
        panel: {
            background: '#160f0c',
            border: '#5a2a14',
            ink: '#f8ebe2',
            icon: '#ff8c4a',
            heading: '#ff6a1a',
            mono: false,
        },
    },
    snake: {
        name: 'Bronzen slang',
        description: 'Een bronzen slang kronkelt om donker hout, kop vooraan met groene ogen. Spoor: giftig groen.',
        accent: '#7fdc6a',
        staff: '<path d="M16,-3.2 L180,-4.6 L180,4.6 L16,3.2 Z" fill="url(#gWood)"/><path d="M18,0 C26,-9 34,9 44,0 C54,-9 62,9 72,0 C82,-9 90,9 100,0 C110,-9 118,9 128,0 C136,-7 142,6 150,0" stroke="#1a0f05" stroke-width="5.4" fill="none" stroke-linecap="round"/><path d="M18,0 C26,-9 34,9 44,0 C54,-9 62,9 72,0 C82,-9 90,9 100,0 C110,-9 118,9 128,0 C136,-7 142,6 150,0" stroke="url(#gBronze)" stroke-width="3.8" fill="none" stroke-linecap="round"/><path d="M-3,-1.5 L1,0 L-3,1.5" stroke="#c0182b" stroke-width=".9" fill="none"/><path d="M1,0 C2,-6 10,-8 16,-5 C20,-3 21,3 16,5 C10,8 2,6 1,0Z" fill="url(#gBronze)" stroke="#1a0f05" stroke-width=".8"/><circle cx="8" cy="-3.4" r="1.4" fill="#7fdc6a"/><circle cx="8" cy="3.4" r="1.4" fill="#7fdc6a"/><path d="M12,-4.5 C14,-2 14,2 12,4.5" stroke="#5a3a18" stroke-width=".6" fill="none"/><path d="M180,-5.4 L186,-5 C196,-5 200,-1 199,2 C197,6 191,6 191,2" stroke="url(#gBronze)" stroke-width="3" fill="none" stroke-linecap="round"/>',
        slim: false,
        trail: { width: 3, from: [150, 235, 130], to: [25, 70, 30], glow: 2, life: 900 },
        panel: {
            background: '#10160f',
            border: '#33502c',
            ink: '#eaf5e6',
            icon: '#94e680',
            heading: '#7fdc6a',
            mono: false,
        },
    },
    skull: {
        name: 'Schedel',
        description:
            'Een schedeltje van bot met saffieren ogen, een ijzeren kraag met punten en een greep van ossenbloed-leer. Spoor: koud blauw.',
        accent: '#58a8ff',
        staff: '<path d="M2,0 C2,-9 10,-11 15,-8 C18,-6 19,-4 19,-2.6 L23,-2.6 L23,2.6 L19,2.6 C19,4 18,6 15,8 C10,11 2,9 2,0Z" fill="url(#gBone)"/><ellipse cx="12" cy="-3.6" rx="2.6" ry="2.2" fill="#0a0d14"/><ellipse cx="12" cy="3.6" rx="2.6" ry="2.2" fill="#0a0d14"/><circle cx="12" cy="-3.6" r="1" fill="#58a8ff"/><circle cx="12" cy="3.6" r="1" fill="#58a8ff"/><path d="M16,-.8 L17.4,0 L16,.8Z" fill="#2a2418"/><path d="M20,-2.6v5.2M21.5,-2.6v5.2" stroke="#7a6d56" stroke-width=".6"/><path d="M23,-6 L31,-6 L31,6 L23,6Z" fill="url(#gIron)"/><path d="M24,-6 L27,-10 L30,-6Z M24,6 L27,10 L30,6Z" fill="url(#gIron)"/><path d="M31,-3 L136,-4.2 L136,4.2 L31,3 Z" fill="url(#gLacquer)"/><rect x="62" y="-4" width="3.4" height="8" fill="url(#gBone)"/><rect x="100" y="-4.4" width="3.4" height="8.8" fill="url(#gBone)"/><path d="M136,-5.4 L182,-5.2 L182,5.2 L136,5.4Z" fill="url(#gOxblood)"/><path d="M139,-5.3 l5,10.6 M144,-5.3 l-5,10.6 M146.5,-5.3 l5,10.6 M151.5,-5.3 l-5,10.6 M154,-5.3 l5,10.6 M159,-5.3 l-5,10.6 M161.5,-5.3 l5,10.6 M166.5,-5.3 l-5,10.6 M169,-5.3 l5,10.6 M174,-5.3 l-5,10.6 M176.5,-5.3 l5,10.6 M181.5,-5.3 l-5,10.6" stroke="#1a0506" stroke-width=".9"/><rect x="181" y="-6" width="5" height="12" rx="1.4" fill="url(#gIron)"/><path d="M186,-4.5 L203,0 L186,4.5Z" fill="url(#gIron)"/>',
        slim: false,
        trail: { width: 3, from: [130, 195, 255], to: [15, 35, 80], glow: 3, life: 950 },
        panel: {
            background: '#0d1119',
            border: '#27406a',
            ink: '#e8f0fb',
            icon: '#7fbcff',
            heading: '#58a8ff',
            mono: false,
        },
    },
    storm: {
        name: 'Stormkooi',
        description:
            'Een blauwe bliksembol in een stalen kooi, koperen spoelen onder de kraag en een greep met klinknagels. Spoor: een harde ontlading.',
        accent: '#4aa8ff',
        staff: '<circle cx="11" cy="0" r="8.6" fill="url(#gStorm)"/><path d="M7,-4 L11,-1 L9,1 L14,4" stroke="#fff" stroke-width="1" fill="none" stroke-linejoin="round"/><path d="M22,-2 C20,-13 4,-13 0,-3 M22,2 C20,13 4,13 0,3 M23,0 C16,-6 6,-6 1,0 M23,0 C16,6 6,6 1,0" stroke="#aeb6c0" stroke-width="1.5" fill="none"/><rect x="21" y="-6" width="8" height="12" rx="2" fill="url(#gSteel)"/><path d="M29,-3.2 L134,-4.2 L134,4.2 L29,3.2 Z" fill="url(#gSteel)"/><g fill="url(#gBronze)"><rect x="32" y="-4.6" width="2.4" height="9.2"/><rect x="36" y="-4.6" width="2.4" height="9.2"/><rect x="40" y="-4.6" width="2.4" height="9.2"/><rect x="44" y="-4.6" width="2.4" height="9.2"/></g><path d="M134,-5.6 L182,-5.4 L182,5.4 L134,5.6Z" fill="url(#gLacquer)"/><g fill="#c9d0d8"><circle cx="142" cy="-3" r=".9"/><circle cx="142" cy="3" r=".9"/><circle cx="158" cy="-3" r=".9"/><circle cx="158" cy="3" r=".9"/><circle cx="174" cy="-3" r=".9"/><circle cx="174" cy="3" r=".9"/></g><rect x="181" y="-6.4" width="5" height="12.8" rx="1.5" fill="url(#gSteel)"/><path d="M186,-5.5 L196,-5.5 L200,0 L196,5.5 L186,5.5Z" fill="url(#gSteel)"/><circle cx="194" cy="0" r="1.8" fill="#4aa8ff"/>',
        slim: false,
        trail: { width: 2.4, from: [215, 238, 255], to: [50, 130, 255], glow: 6, life: 520, jag: true },
        panel: {
            background: '#0c1320',
            border: '#284a78',
            ink: '#e8f3ff',
            icon: '#7cc0ff',
            heading: '#4aa8ff',
            mono: false,
        },
    },
    claw: {
        name: 'Klauw en obsidiaan',
        description:
            'Drie ijzeren klauwen houden een donkerpaarse bol vast. IJzeren schacht, leren greep. Spoor: een violette rooklijn.',
        accent: '#b48cff',
        staff: '<path d="M30,-3.4 L132,-4.4 L132,4.4 L30,3.4 Z" fill="url(#gIron)"/><path d="M24,-4 C18,-13 7,-15 1,-10 L3,-7.5 C8,-11 16,-10 21,-2Z M24,4 C18,13 7,15 1,10 L3,7.5 C8,11 16,10 21,2Z" fill="url(#gIron)"/><circle cx="11" cy="0" r="9.5" fill="url(#gVoid)"/><ellipse cx="7.5" cy="-3.5" rx="3" ry="1.8" fill="#fff" fill-opacity=".35"/><path d="M18,-7 C16,-12 11,-13 7,-11.5 L8,-10 C11,-11 14,-10 16,-6Z" fill="url(#gIron)"/><rect x="21" y="-6.5" width="10" height="13" rx="2" fill="url(#gIron)"/><path d="M24,-6.5v13M28,-6.5v13" stroke="#0c0d10" stroke-width=".8"/><rect x="64" y="-4.6" width="5" height="9.2" rx="1" fill="url(#gIron)"/><path d="M132,-5.5 L182,-5.2 L182,5.2 L132,5.5Z" fill="url(#gLeather)"/><path d="M135,-5.4 l4,10.8 M142,-5.4 l4,10.8 M149,-5.4 l4,10.8 M156,-5.4 l4,10.8 M163,-5.4 l4,10.8 M170,-5.4 l4,10.8 M177,-5.4 l4,10.8" stroke="#120b07" stroke-width="1.1"/><rect x="181" y="-6.5" width="5" height="13" rx="1.5" fill="url(#gIron)"/><path d="M186,-5 L196,-3 L201,0 L196,3 L186,5Z" fill="url(#gIron)"/><circle cx="195" cy="0" r="1.8" fill="#b48cff"/>',
        slim: false,
        trail: { width: 3, from: [200, 170, 255], to: [60, 40, 95], glow: 3, life: 950 },
        panel: {
            background: '#14111c',
            border: '#3a2f52',
            ink: '#efe9fb',
            icon: '#c4a6ff',
            heading: '#b48cff',
            mono: false,
        },
    },
    bone: {
        name: 'Bot en robijn',
        description:
            'Een geslepen robijn in een gouden zetting op een schacht van botsegmenten, met een zwarte leren greep. Spoor: diep rood.',
        accent: '#e0384c',
        staff: '<path d="M0,0 L6,-6.5 L15,-6.5 L19,0 L15,6.5 L6,6.5Z" fill="url(#gRuby)"/><path d="M6,-6.5 L9,0 L6,6.5 M15,-6.5 L12,0 L15,6.5 M9,0 H12 M0,0 H9" stroke="#ff9aa6" stroke-opacity=".5" stroke-width=".7" fill="none"/><path d="M15,-6.5 L19,-8 L19,-4Z M15,6.5 L19,8 L19,4Z" fill="url(#gGold)"/><rect x="18" y="-5.5" width="6" height="11" rx="1.5" fill="url(#gGold)"/><path d="M24,-4.800000000000001 Q27,-3.2 35,-2.8000000000000003 Q43,-3.2 46,-4.800000000000001 L46,4.800000000000001 Q43,3.2 35,2.8000000000000003 Q27,3.2 24,4.800000000000001Z" fill="url(#gBone)"/><ellipse cx="46" cy="0" rx="2" ry="5" fill="#b5a88c"/><path d="M47,-5.1 Q50,-3.5 58,-3.1 Q66,-3.5 69,-5.1 L69,5.1 Q66,3.5 58,3.1 Q50,3.5 47,5.1Z" fill="url(#gBone)"/><ellipse cx="69" cy="0" rx="2" ry="5.3" fill="#b5a88c"/><path d="M70,-5.4 Q73,-3.8000000000000003 81,-3.4000000000000004 Q89,-3.8000000000000003 92,-5.4 L92,5.4 Q89,3.8000000000000003 81,3.4000000000000004 Q73,3.8000000000000003 70,5.4Z" fill="url(#gBone)"/><ellipse cx="92" cy="0" rx="2" ry="5.6000000000000005" fill="#b5a88c"/><path d="M93,-5.699999999999999 Q96,-4.1 104,-3.6999999999999997 Q112,-4.1 115,-5.699999999999999 L115,5.699999999999999 Q112,4.1 104,3.6999999999999997 Q96,4.1 93,5.699999999999999Z" fill="url(#gBone)"/><ellipse cx="115" cy="0" rx="2" ry="5.8999999999999995" fill="#b5a88c"/><path d="M116,-6 Q119,-4.4 127,-4 Q135,-4.4 138,-6 L138,6 Q135,4.4 127,4 Q119,4.4 116,6Z" fill="url(#gBone)"/><ellipse cx="138" cy="0" rx="2" ry="6.2" fill="#b5a88c"/><path d="M139,-5.6 L182,-5.4 L182,5.4 L139,5.6Z" fill="url(#gLeather)"/><path d="M141,-5.5 l5,11 M146,-5.5 l-5,11 M148,-5.5 l5,11 M153,-5.5 l-5,11 M155,-5.5 l5,11 M160,-5.5 l-5,11 M162,-5.5 l5,11 M167,-5.5 l-5,11 M169,-5.5 l5,11 M174,-5.5 l-5,11 M176,-5.5 l5,11 M181,-5.5 l-5,11" stroke="#0e0806" stroke-width=".9"/><ellipse cx="190" cy="0" rx="9" ry="7.5" fill="url(#gBone)"/><ellipse cx="193" cy="-2.5" rx="2.4" ry="1.4" fill="#fff" fill-opacity=".45"/>',
        slim: false,
        trail: { width: 3, from: [255, 110, 120], to: [90, 10, 20], glow: 2, life: 900 },
        panel: {
            background: '#1a1012',
            border: '#4a2a2e',
            ink: '#f7ecea',
            icon: '#ff6b7a',
            heading: '#e0384c',
            mono: false,
        },
    },
    crystal: {
        name: 'Kristalscepter',
        description:
            'Een lang geslepen ijskristal in een zilveren kroon, zilveren schacht en een greep van donkerblauw leer. Spoor: ijsblauw en dun.',
        accent: '#8fd0ff',
        staff: '<path d="M0,0 L9,-6.5 L28,-6 L28,6 L9,6.5Z" fill="url(#gIce)" fill-opacity=".95"/><path d="M9,-6.5 L13,0 L9,6.5 M13,0 H28 M0,0 L13,0" stroke="#fff" stroke-opacity=".6" stroke-width=".7" fill="none"/><path d="M24,-8.5 L31,-5 L31,5 L24,8.5 L27,4 L27,-4Z" fill="url(#gSilver)"/><path d="M22,-1 L28,0 L22,1Z" fill="url(#gSilver)"/><rect x="30" y="-5.5" width="7" height="11" rx="2" fill="url(#gSilver)"/><path d="M37,-2.8 L134,-3.8 L134,3.8 L37,2.8 Z" fill="url(#gSilver)"/><rect x="84" y="-4.4" width="4" height="8.8" rx="1" fill="url(#gSilver)"/><path d="M134,-5.4 L182,-5.2 L182,5.2 L134,5.4Z" fill="url(#gNavy)"/><rect x="146" y="-5.6" width="3" height="11.2" fill="url(#gSilver)"/><rect x="166" y="-5.5" width="3" height="11" fill="url(#gSilver)"/><rect x="181" y="-6.4" width="5" height="12.8" rx="1.5" fill="url(#gSilver)"/><circle cx="193" cy="0" r="7" fill="url(#gSilver)"/>',
        slim: false,
        trail: { width: 2.6, from: [230, 245, 255], to: [80, 150, 220], glow: 0, life: 800, taper: true },
        panel: {
            background: '#0f1622',
            border: '#2d4766',
            ink: '#eaf4ff',
            icon: '#a8dcff',
            heading: '#8fd0ff',
            mono: false,
        },
    },
    druid: {
        name: 'Druïdentak',
        description:
            'Een knoestige tak die om een gloeiende barnsteen heen groeit, eindigend in een wortelknop. Spoor: warm barnsteen.',
        accent: '#f0a030',
        staff: '<circle cx="11" cy="0" r="8.5" fill="url(#gAmber)"/><ellipse cx="8" cy="-3" rx="2.6" ry="1.6" fill="#fff" fill-opacity=".45"/><path d="M24,-3 C18,-14 2,-15 0,-5 C1,-2 3,-2 4,-4 C6,-11 16,-10 20,-1Z" fill="url(#gWood)"/><path d="M24,3 C18,14 4,14 3,6 C4,3 6,3 7,5 C9,10 16,9 20,1Z" fill="url(#gWood)"/><path d="M18,-4.5 C40,-6 52,-3.5 70,-4.8 C88,-6 104,-3.5 122,-5 C140,-6.5 160,-5 178,-6 L180,6 C160,5.2 140,6.6 122,5 C104,3.6 88,6 70,4.8 C52,3.6 40,5.8 18,4.5Z" fill="url(#gWood)"/><path d="M30,-1 C60,-2.5 90,0 120,-1.5 C140,-2.5 160,-1 176,-2" stroke="#8a5a34" stroke-width=".8" fill="none"/><ellipse cx="62" cy="-1" rx="3.4" ry="2.6" fill="#2a170c"/><ellipse cx="118" cy="1.4" rx="3" ry="2.2" fill="#2a170c"/><path d="M44,-5 l3,-5 l2,5Z M96,4.6 l3,5 l2,-5Z" fill="url(#gWood)"/><path d="M178,-6 C186,-11 198,-9 202,-4 C198,-3 196,0 202,4 C198,9 186,11 178,6Z" fill="url(#gWood)"/>',
        slim: false,
        trail: { width: 3, from: [255, 200, 100], to: [120, 55, 10], glow: 4, life: 950 },
        panel: {
            background: '#1b140c',
            border: '#4d3a20',
            ink: '#f7efe2',
            icon: '#ffbf5c',
            heading: '#f0a030',
            mono: false,
        },
    },
    halo: {
        name: 'Gouden ring',
        description:
            'Een gouden ring met een smaragd die erin zweeft, op zwart gelakt hout met gouden banden. Spoor: rustig goud.',
        accent: '#e8c060',
        staff: '<circle cx="12" cy="0" r="10.5" fill="none" stroke="url(#gGold)" stroke-width="3.2"/><path d="M12,-5.5 L16,0 L12,5.5 L8,0Z" fill="url(#gEmerald)"/><path d="M12,-5.5 L12,5.5 M8,0 H16" stroke="#d8ffe6" stroke-opacity=".5" stroke-width=".6"/><path d="M22,-2.6 L34,-3.4 L34,3.4 L22,2.6Z" fill="url(#gGold)"/><rect x="33" y="-5" width="6" height="10" rx="1.5" fill="url(#gGold)"/><path d="M39,-3 L138,-4.2 L138,4.2 L39,3 Z" fill="url(#gLacquer)"/><rect x="70" y="-4" width="3" height="8" fill="url(#gGold)"/><rect x="136" y="-5.6" width="5" height="11.2" rx="1" fill="url(#gGold)"/><path d="M141,-5.2 L182,-5 L182,5 L141,5.2Z" fill="url(#gLacquer)"/><path d="M143,5 C146,0 146,0 149,-5 M151,5 C154,0 154,0 157,-5 M159,5 C162,0 162,0 165,-5 M167,5 C170,0 170,0 173,-5 M175,5 C178,0 178,0 181,-5" stroke="url(#gGold)" stroke-width="1" fill="none"/><path d="M181,-6 L190,-6 C198,-6 201,-3 201,0 C201,3 198,6 190,6 L181,6Z" fill="url(#gGold)"/>',
        slim: false,
        trail: { width: 2.6, from: [255, 225, 140], to: [140, 100, 25], glow: 0, life: 850 },
        panel: {
            background: '#121110',
            border: '#5a4a24',
            ink: '#f6f1e4',
            icon: '#f0cf78',
            heading: '#e8c060',
            mono: false,
        },
    },
    thorn: {
        name: 'Sleedoorn',
        description:
            'Knoestig zwart hout met doornstompen, schors op het handvat en een ruwe knop. Spoor: een dunne gloeiende sintel.',
        accent: '#d0563a',
        staff: '<path d="M0,-1.6 Q60,-2.6 120,-4 L120,4 Q60,2.6 0,1.6Z" fill="#2a1a14"/><path d="M2,-1 Q60,-1.8 118,-2.6" stroke="#4a3022" stroke-width="1" fill="none"/><path d="M30,-2 l3,-6 l2,6Z M62,2.4 l3,6 l2,-6Z M98,-3.2 l4,-7 l2,7Z M45,2 l2,4 l2,-4Z" fill="#2a1a14"/><ellipse cx="78" cy="0" rx="4" ry="3.4" fill="#3d281c"/><ellipse cx="78" cy="0" rx="1.6" ry="1.2" fill="#1a0f0a"/><path d="M120,-5.5 C140,-6.5 160,-5 186,-6.5 L186,6.5 C160,5 140,6.5 120,5.5Z" fill="#3b261b"/><path d="M126,-3 l10,2 M142,2 l12,-1 M160,-3 l9,2 M172,3 l10,-2" stroke="#1e130e" stroke-width="1.4"/><path d="M184,-7 C192,-11 202,-6 201,0 C202,7 192,11 184,7Z" fill="#2a1a14"/><circle cx="194" cy="-2" r="1.6" fill="#4a3022"/><circle cx="0" cy="0" r="2" fill="#d0563a"/>',
        slim: true,
        trail: { width: 2.6, from: [255, 120, 70], to: [90, 30, 20], glow: 3, life: 900 },
        panel: {
            background: '#1d140f',
            border: '#4a3022',
            ink: '#efe4da',
            icon: '#e07a58',
            heading: '#d0563a',
            mono: false,
        },
    },
    antler: {
        name: 'Gewei en zilver',
        description:
            'Een ebbenhouten schacht, een handvat van hertengewei en zilveren beslag. Spoor: een koude zilveren lijn die dunner wordt.',
        accent: '#c9d2de',
        staff: '<path d="M4,-1.4 L116,-3.4 L116,3.4 L4,1.4 Z" fill="#15161a"/><path d="M6,-.6 L114,-1.6" stroke="#3e414a" stroke-width="1"/><path d="M0,-1.6 L6,-1.6 L6,1.6 L0,1.6Z" fill="#c9ced6"/><rect x="114" y="-5" width="10" height="10" rx="1.5" fill="#c9ced6"/><path d="M117,-5v10M121,-5v10" stroke="#8a919c" stroke-width=".8"/><path d="M124,-5 C145,-6.5 165,-4 186,-6 L186,6 C165,4.5 145,7 124,5Z" fill="#d9ccb3"/><g fill="#b6a684"><circle cx="132" cy="-2" r="1.3"/><circle cx="140" cy="2.5" r="1.1"/><circle cx="151" cy="-3" r="1.4"/><circle cx="160" cy="1.5" r="1"/><circle cx="170" cy="-2.5" r="1.3"/><circle cx="178" cy="3" r="1.1"/></g><path d="M186,-6.5 L196,-5 Q202,0 196,5 L186,6.5Z" fill="#c9ced6"/><path d="M190,-5.5v11" stroke="#8a919c" stroke-width=".8"/>',
        slim: true,
        trail: { width: 2.8, from: [240, 244, 250], to: [130, 140, 158], glow: 0, life: 800, taper: true },
        panel: {
            background: '#18191d',
            border: '#c9ced6',
            ink: '#f1f3f6',
            icon: '#dfe5ee',
            heading: '#c9d2de',
            mono: false,
        },
    },
    spiral: {
        name: 'Spiraal en koper',
        description:
            'Notenhout met een gedraaide groef vol koperdraad en een bergkristal als knop. Spoor: een warme koperen lijn.',
        accent: '#d9823f',
        staff: '<path d="M0,-1.6 Q60,-2.4 118,-3.8 L118,3.8 Q60,2.4 0,1.6Z" fill="#5b3a22"/><path d="M8,1.6 L13,-1.6 M16,1.76 L21,-1.76 M24,1.9200000000000002 L29,-1.9200000000000002 M32,2.08 L37,-2.08 M40,2.24 L45,-2.24 M48,2.4000000000000004 L53,-2.4000000000000004 M56,2.56 L61,-2.56 M64,2.72 L69,-2.72 M72,2.88 L77,-2.88 M80,3.04 L85,-3.04 M88,3.2 L93,-3.2 M96,3.3600000000000003 L101,-3.3600000000000003 M104,3.52 L109,-3.52 M112,3.68 L117,-3.68" stroke="#d9823f" stroke-width="1.3"/><path d="M118,-4 C130,-5 136,-8 146,-8 C156,-8 160,-5 168,-5 L178,-6.5 L178,6.5 L168,5 C160,5 156,8 146,8 C136,8 130,5 118,4Z" fill="#6b4529"/><path d="M128,-5v10M164,-5v10" stroke="#d9823f" stroke-width="1.6"/><path d="M140,-7.6 C146,-2 146,2 140,7.6M152,-7.6 C146,-2 146,2 152,7.6" stroke="#3e2615" stroke-width="1" fill="none"/><path d="M178,-6.5 L188,-7 L202,0 L188,7 L178,6.5Z" fill="#dcebf3" fill-opacity=".9" stroke="#8fb0c3" stroke-width="1"/><path d="M188,-7 L194,0 L188,7 M194,0 H202" stroke="#8fb0c3" stroke-width=".8" fill="none"/>',
        slim: true,
        trail: { width: 3.2, from: [240, 160, 95], to: [110, 55, 25], glow: 4, life: 1000 },
        panel: {
            background: '#21160e',
            border: '#7a4e2c',
            ink: '#f5e9dc',
            icon: '#e89a5c',
            heading: '#d9823f',
            mono: false,
        },
    },
    rune: {
        name: 'Ebben met runen',
        description:
            'Recht zwart ebbenhout, een ring van been en runen in het handvat gekerfd. Spoor: een uitgehakte witte groef.',
        accent: '#e6dcc8',
        staff: '<path d="M5,-1.4 L112,-3.4 L112,3.4 L5,1.4 Z" fill="#101114"/><path d="M7,-.5 L110,-1.4" stroke="#2c2e34" stroke-width="1"/><path d="M0,-1.6 L5,-1.4 L5,1.4 L0,1.6Z" fill="#e6dcc8"/><rect x="112" y="-4.6" width="7" height="9.2" rx="1" fill="#e6dcc8"/><path d="M119,-5 L186,-5.6 L186,5.6 L119,5Z" fill="#17181c"/><path d="M128,-3v6M128,-3l3,2M136,3l3,-6l3,6M148,-3v6l3,-3l-3,-3M158,-3l3,6l3,-6M170,-3v6M167,0h6M178,-3l3,3l-3,3" stroke="#e6dcc8" stroke-width="1.1" fill="none" stroke-linecap="round" stroke-linejoin="round"/><path d="M186,-6 L194,-6 L200,-2.5 L200,2.5 L194,6 L186,6Z" fill="#5a5f66"/><path d="M194,-6v12" stroke="#3b3f45" stroke-width="1"/>',
        slim: true,
        trail: { width: 4, from: [230, 220, 200], to: [230, 220, 200], glow: 0, life: 1300, chisel: true },
        panel: {
            background: '#111216',
            border: '#4a4c52',
            ink: '#efe9de',
            icon: '#e6dcc8',
            heading: '#e6dcc8',
            mono: false,
        },
    },
    forged: {
        name: 'Gesmeed staal',
        description:
            'Een met de hand gesmede staaf met een gedraaid stuk, leer om de greep en een ring als knop. Spoor: heet ijzer dat afkoelt.',
        accent: '#ff7a2f',
        staff: '<path d="M4,-1.4 L120,-3.6 L120,3.6 L4,1.4 Z" fill="#3a3d42"/><g fill="#5a5e65"><circle cx="20" cy="-.5" r=".8"/><circle cx="34" cy=".8" r=".9"/><circle cx="104" cy="-1" r="1"/></g><path d="M50,2.6 L54,-2.6 M57,2.6 L61,-2.6 M64,2.6 L68,-2.6 M71,2.6 L75,-2.6 M78,2.6 L82,-2.6 M85,2.6 L89,-2.6 M92,2.6 L96,-2.6" stroke="#7a7f88" stroke-width="2"/><path d="M0,-1.6 L5,-1.4 L5,1.4 L0,1.6Z" fill="#ff7a2f"/><circle cx="1" cy="0" r="1.2" fill="#ffd2a8"/><path d="M120,-5.5 L182,-5.5 L182,5.5 L120,5.5Z" fill="#4a2f1e"/><path d="M122,-5.5 L128,5.5 M128,-5.5 L122,5.5 M129.5,-5.5 L135.5,5.5 M135.5,-5.5 L129.5,5.5 M137,-5.5 L143,5.5 M143,-5.5 L137,5.5 M144.5,-5.5 L150.5,5.5 M150.5,-5.5 L144.5,5.5 M152,-5.5 L158,5.5 M158,-5.5 L152,5.5 M159.5,-5.5 L165.5,5.5 M165.5,-5.5 L159.5,5.5 M167,-5.5 L173,5.5 M173,-5.5 L167,5.5 M174.5,-5.5 L180.5,5.5 M180.5,-5.5 L174.5,5.5" stroke="#2e1c11" stroke-width="1"/><circle cx="192" cy="0" r="8" fill="none" stroke="#3a3d42" stroke-width="3.4"/>',
        slim: true,
        trail: { width: 4, from: [255, 122, 47], to: [70, 70, 76], glow: 5, life: 900 },
        panel: {
            background: '#1c1c20',
            border: '#45454c',
            ink: '#ececf0',
            icon: '#ff9a5c',
            heading: '#ff7a2f',
            mono: false,
        },
    },
};

export const wandKeys = Object.keys(wandDesigns) as WandKey[];

/** The gradients every wand is painted with, as the content of an SVG `<defs>`. */
export const wandGradients =
    '<linearGradient id="gIron" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1c1d22"/><stop offset=".3" stop-color="#777c86"/><stop offset=".55" stop-color="#34363c"/><stop offset="1" stop-color="#0d0e11"/></linearGradient><linearGradient id="gSilver" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5d646e"/><stop offset=".3" stop-color="#f5f8fc"/><stop offset=".6" stop-color="#a7afba"/><stop offset="1" stop-color="#3f454e"/></linearGradient><linearGradient id="gGold" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6e4a12"/><stop offset=".3" stop-color="#ffe7a0"/><stop offset=".6" stop-color="#c8962e"/><stop offset="1" stop-color="#4a300a"/></linearGradient><linearGradient id="gBone" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9a8b70"/><stop offset=".3" stop-color="#f6eedd"/><stop offset=".65" stop-color="#cdbfa2"/><stop offset="1" stop-color="#7a6d56"/></linearGradient><linearGradient id="gWood" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#25140a"/><stop offset=".3" stop-color="#8a5a34"/><stop offset=".6" stop-color="#4e2f1a"/><stop offset="1" stop-color="#1a0d06"/></linearGradient><linearGradient id="gLeather" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1e130c"/><stop offset=".35" stop-color="#5a3a24"/><stop offset="1" stop-color="#160d08"/></linearGradient><linearGradient id="gNavy" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0d1626"/><stop offset=".35" stop-color="#2f4a74"/><stop offset="1" stop-color="#0a111d"/></linearGradient><linearGradient id="gLacquer" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#050506"/><stop offset=".3" stop-color="#4a4a54"/><stop offset=".5" stop-color="#16161a"/><stop offset="1" stop-color="#030304"/></linearGradient><linearGradient id="gIce" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2f7fc2"/><stop offset=".35" stop-color="#ffffff"/><stop offset=".6" stop-color="#9fd8ff"/><stop offset="1" stop-color="#1f5a92"/></linearGradient><radialGradient id="gVoid" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#d4b8ff"/><stop offset=".35" stop-color="#6a34b4"/><stop offset="1" stop-color="#10051c"/></radialGradient><radialGradient id="gRuby" cx=".35" cy=".3" r=".8"><stop offset="0" stop-color="#ffc0c6"/><stop offset=".4" stop-color="#d0182e"/><stop offset="1" stop-color="#3a0008"/></radialGradient><radialGradient id="gAmber" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#fff2b8"/><stop offset=".4" stop-color="#e88c18"/><stop offset="1" stop-color="#4a2000"/></radialGradient><radialGradient id="gEmerald" cx=".35" cy=".3" r=".8"><stop offset="0" stop-color="#d0ffe0"/><stop offset=".45" stop-color="#1fa05a"/><stop offset="1" stop-color="#03301a"/></radialGradient><radialGradient id="gPearl" cx=".35" cy=".3" r=".8"><stop offset="0" stop-color="#ffffff"/><stop offset=".5" stop-color="#dfe3ee"/><stop offset="1" stop-color="#7d8496"/></radialGradient><linearGradient id="gBirch" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#a39e90"/><stop offset=".3" stop-color="#f6f3ea"/><stop offset=".65" stop-color="#d2cdbf"/><stop offset="1" stop-color="#8a8577"/></linearGradient><linearGradient id="gSlate" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#151a24"/><stop offset=".35" stop-color="#4a5570"/><stop offset="1" stop-color="#10141c"/></linearGradient><linearGradient id="gBasalt" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0b0908"/><stop offset=".3" stop-color="#3d3532"/><stop offset=".55" stop-color="#191514"/><stop offset="1" stop-color="#060504"/></linearGradient><linearGradient id="gBronze" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4a2a10"/><stop offset=".3" stop-color="#e6ae6c"/><stop offset=".6" stop-color="#9a6630"/><stop offset="1" stop-color="#2a1808"/></linearGradient><linearGradient id="gOxblood" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1e0507"/><stop offset=".35" stop-color="#6a1a20"/><stop offset="1" stop-color="#160304"/></linearGradient><linearGradient id="gSteel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2a313a"/><stop offset=".3" stop-color="#b8c4d2"/><stop offset=".6" stop-color="#5a6574"/><stop offset="1" stop-color="#1a1f26"/></linearGradient><radialGradient id="gStorm" cx=".4" cy=".35" r=".75"><stop offset="0" stop-color="#eef8ff"/><stop offset=".4" stop-color="#3aa0ff"/><stop offset="1" stop-color="#061a34"/></radialGradient>';

/** A wand's drawing with its rim of light; the first wands are stretched to their width. */
export function wandDrawing(design: WandDesign): string {
    return design.slim
        ? `<g transform="scale(1 1.5)" style="filter:drop-shadow(0 0 1px rgba(255,255,255,.6))">${design.staff}</g>`
        : `<g style="filter:drop-shadow(0 0 1px rgba(255,255,255,.35))">${design.staff}</g>`;
}

/** The design for a stored key, or the default wand when the key is unknown. */
export function wandDesign(key: string | undefined): WandDesign {
    return wandDesigns[key as WandKey] ?? wandDesigns[defaultWand];
}

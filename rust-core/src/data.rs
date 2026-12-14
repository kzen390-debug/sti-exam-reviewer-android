pub fn updater_config_json() -> &'static str {
    r#"{
  "workerLatestUrl": "https://sti-reviewer-updater.kaelbuilds-apps.workers.dev/latest",
  "workerDownloadUrl": "https://sti-reviewer-updater.kaelbuilds-apps.workers.dev/download",
  "githubRepoUrl": "https://github.com/kzen390-debug/sti-exam-reviewer-android",
  "packageId": "edu.sti.kalibo.reviewer"
}"#
}

pub fn schedule_json() -> &'static str {
    r#"[
  {"date":"2026-12-15","day":"Tuesday, Dec 15, 2026","time":"8:00 AM - 9:15 AM","subject":"Fundamentals of Mixed Signals and Sensors","room":"STI College Kalibo - ELAB","section":"BSCPE 3-1","note":"Wear complete school uniform."},
  {"date":"2026-12-15","day":"Tuesday, Dec 15, 2026","time":"2:00 PM - 3:15 PM","subject":"Engineering Economics","room":"STI College Kalibo - Room 302","section":"BSCPE 3-1","note":"Wear complete school uniform."},
  {"date":"2026-12-16","day":"Wednesday, Dec 16, 2026","time":"8:00 AM - 9:15 AM","subject":"Logic Circuits and Design","room":"STI College Kalibo - Room 301","section":"BSCPE 3-1","note":"Wear complete school uniform."},
  {"date":"2026-12-16","day":"Wednesday, Dec 16, 2026","time":"2:00 PM - 3:15 PM","subject":"Data and Digital Communications","room":"STI College Kalibo - ELAB","section":"BSCPE 3-1","note":"Wear complete school uniform."},
  {"date":"2026-12-17","day":"Thursday, Dec 17, 2026","time":"11:00 AM - 12:15 PM","subject":"Computer Systems Architecture (CPE Elective 1)","room":"STI College Kalibo - Room 303","section":"BSCPE 3-1","note":"Wear complete school uniform."},
  {"date":"2026-12-17","day":"Thursday, Dec 17, 2026","time":"12:30 PM - 1:45 PM","subject":"Feedback and Control Systems","room":"STI College Kalibo - ELAB","section":"BSCPE 3-1","note":"Wear complete school uniform."}
]"#
}

pub fn handouts_json() -> &'static str {
    r#"[
  {
    "id": "mss-06",
    "subject": "Mixed Signals & Sensors",
    "quarter": "Final",
    "module": "06 Basic Control Devices (06 Handout 1)",
    "formulas": [
      "Contactor Exciting Current: I = S / E",
      "3-Phase Apparent Power: S = E * I * sqrt(3)",
      "Rheostat Power: P = I^2 * R (halving I drops P to 1/4)",
      "SCR Gate Current: I_G = (V_TRIG - V_GK) / R_G",
      "SCR Anode Current: I_A = (V_A - V_AK) / R_A | If I_A < I_H -> OFF"
    ],
    "points": [
      "Circuit Control Devices turn on, turn off, start, stop, or redirect current flow in an electrical circuit.",
      "Switch Contacts: Opening contacts = break or open the circuit; closing contacts = make or complete the circuit. Symbols include Normally Closed (NC), Normally Open (NO), limit, foot, pressure, level, temperature-actuated, flow, and selector switches.",
      "Switch Categories: Manual Switch (person-operated: light switch, ignition switch, TV channel selector), Automatic Switch (mechanical/electrical device: thermostat, distributor), Multicontact Switch (controls more than one circuit or selects one of several circuits).",
      "Poles & Throws: Poles = number of input circuit terminals; Throws = number of output circuit terminals. SPST (Single Pole Single Throw: 1 input pole, 1 output throw; knife blade / hinged pawl). SPDT (Single Pole Double Throw: 1 wire in, 2 wires out; high/low beams). MPMT / Gang Switch (Multiple Pole Multiple Throw: movable contacts wired in parallel).",
      "Time Delay Switch: Uses a heating element and a normally closed bimetal strip. Current heats the element, bending the bimetal strip to open contacts; stays open while hot.",
      "Flasher: Like a time delay switch, except opening contacts cuts current to the heating element so it cools, re-closes, and repeats until power is removed.",
      "Rotary & Wafer Switches: Rotary switch arranges contacts in a circular or semicircular pattern; Wafer switch places contacts on wafers connected by a shaft.",
      "Solenoids: Electromagnetic switch converting current flow into mechanical movement at a distance. Pulling Type pulls a soft iron bar into coil center; Push/Pull Type uses a permanent magnet core where reversing current pulls in or pushes out the core.",
      "Relays: Remote-control switch using a small current to control a larger current (iron core, electromagnetic coil, movable armature). Key difference vs Solenoid: a relay does NOT have a movable core (plunger), whereas a solenoid does.",
      "Power Relays (Contactors) use small electrical power to switch large amounts of power. Control Relays control low-power circuits or other relays.",
      "Relay Contact Forms: Form A = MAKE | Form B = BREAK | Form C = BREAK-MAKE | Form D = MAKE-BEFORE-BREAK | Form E = BREAK-MAKE BEFORE-BREAK.",
      "Rheostat: Two-connection, wire-wound high-wattage variable resistor for high-current applications to control load power (P = I^2 R). Main advantage: higher power rating.",
      "SCR (Silicon-Controlled Rectifier): Four-layer solid-state current-controlling device (NPNP or PNPN) with 3 terminals: Anode, Gate, Cathode.",
      "SCR OFF State (Forward-Blocking Mode): Anode positive, Gate 0V or disconnected, Cathode negative; junctions J1 and J3 are forward-biased, J2 is reverse-biased.",
      "SCR ON State (Conducting Mode): Triggered when anode-cathode voltage exceeds avalanche voltage OR a positive pulse is applied to the Gate (J2 breaks down). Stays ON without gate voltage; turns OFF only if anode current I_A drops below holding current I_H."
    ],
    "audioScript": [
      "Welcome to Module 6: Basic Control Devices, from Fundamentals of Mixed Signals and Sensors, Finals Handout 1.",
      "Topic 1: Circuit Control Devices and Switches. Circuit control devices turn on, turn off, start, stop, or redirect current flow in an electrical circuit. Opening contacts breaks or opens the circuit, while closing contacts makes or completes the circuit.",
      "Know the main switch symbols: Normally Closed, Normally Open, and actuated types including limit, foot, pressure, level, temperature-actuated, flow, and selector switches.",
      "Switches fall into three categories. First, Manual switches, controlled by a person, like a light switch, ignition switch, or TV channel selector. Second, Automatic switches, controlled by a mechanical or electrical device, like a thermostat or distributor. Third, Multicontact switches, which control more than one circuit or select among circuits.",
      "Remember Poles and Throws: Poles are the number of input circuit terminals, and Throws are the number of output circuit terminals. Single Pole Single Throw, or S P S T, has one input and one output, like a knife blade or hinged pawl switch. Single Pole Double Throw, or S P D T, has one wire in and two wires out, like high beams and low beams. Multiple Pole Multiple Throw, also called a Gang Switch, has multiple inputs and outputs with movable contacts wired in parallel.",
      "Specialized switches: A Time Delay Switch uses a heating element and a normally closed bimetal strip. Current heats the element, bending the strip to open the contacts, and it stays open while hot. A Flasher works the same way, except opening the contacts cuts current to the heating element, allowing it to cool, re-close, and repeat until power is removed. A Rotary Switch arranges contacts in a circle or semicircle, while a Wafer Switch mounts those contacts on wafers connected by a shaft.",
      "Topic 2: Solenoids and Relays. A Solenoid is an electromagnetic switch converting current into mechanical movement at a distance. A Pulling Type pulls a soft iron bar into the coil center. A Push-Pull Type uses a permanent magnet core where reversing current pulls in or pushes out the core.",
      "A Relay is a remote-control switch using a small current to control a larger current, made of an iron core, electromagnetic coil, and movable armature. Key exam distinction: a relay does NOT have a movable core or plunger, whereas a solenoid does.",
      "Power Relays, also called Contactors, use small electrical power to switch large power, while Control Relays control low-power circuits or other relays. For 3-phase contactors, remember: exciting current I equals S divided by E, and 3-phase apparent power S equals E times I times the square root of 3.",
      "Memorize the five Relay Contact Forms: Form A is MAKE. Form B is BREAK. Form C is BREAK-MAKE. Form D is MAKE-BEFORE-BREAK. And Form E is BREAK-MAKE BEFORE-BREAK.",
      "Topic 3: Rheostats and Silicon-Controlled Rectifiers. A Rheostat is a two-connection, wire-wound, high-wattage variable resistor used in high-current applications. Power dissipated is I squared times R, so halving current reduces power to one quarter. Its main advantage is a higher power rating.",
      "An S C R, or Silicon-Controlled Rectifier, is a four-layer solid-state device, N P N P or P N P N, with three terminals: Anode, Gate, and Cathode. In the OFF state, called Forward-Blocking Mode, Anode is positive, Gate is zero volts or disconnected, and Cathode is negative; junctions J1 and J3 are forward-biased while J2 is reverse-biased.",
      "In the ON state, called Conducting Mode, the S C R turns on when anode-cathode voltage exceeds avalanche voltage, OR when a positive pulse hits the Gate, breaking down junction J2. Once ON, gate voltage is no longer needed. It turns OFF only when anode current drops below the holding current, I sub H.",
      "S C R formulas to remember: Gate current equals trigger voltage minus gate-cathode voltage, divided by gate resistance. Anode current equals supply voltage minus anode-cathode voltage, divided by anode resistance. If anode current is less than holding current, the S C R is OFF."
    ],
    "quiz": [
      {"q": "Key difference between a relay and a solenoid?", "a": "A relay has NO movable core (plunger), whereas a solenoid does."},
      {"q": "Which relay contact form is MAKE-BEFORE-BREAK?", "a": "Form D."},
      {"q": "How do you turn OFF a conducting SCR?", "a": "Reduce anode current I_A below holding current I_H."}
    ]
  },
  {
    "id": "econ-07",
    "subject": "Engineering Economics",
    "quarter": "Final",
    "module": "07 Replacement Analysis (07 Handout 1)",
    "formulas": [
      "Defender Total Capital Investment = Fair Market Value + Upgrade/Repair Costs",
      "Unamortized Value (Book Loss) = Book Value - Market Value [Sunk Cost]",
      "Decision Rule: Highest (least negative) PW or Lowest EUAC"
    ],
    "points": [
      "Defender = existing asset currently in use; Challenger = proposed new replacement asset.",
      "Four Major Reasons for Replacement: (1) Physical impairment/deterioration, (2) Altered requirements, (3) Technology, (4) Financing.",
      "Six Factors in Replacement Studies: (1) Acceptance of past errors (only future cash flows matter), (2) Sunk costs, (3) Existing asset value & outsider viewpoint, (4) Economic life of the challenger, (5) Remaining life of the defender, (6) Income tax considerations.",
      "Outsider Viewpoint (Opportunity Cost Approach): Defender Total Capital Investment = Fair Market Value (trade-in/second-hand value) + any upgrade/repair cost needed to make it comparable to the challenger.",
      "Unamortized Value (Book Loss) = Book Value - Market Value is a SUNK COST and is irrelevant except for income tax purposes.",
      "Economic Life: The life that minimizes Equivalent Uniform Annual Cost (EUAC) of owning and operating the asset (often shorter than useful/physical life).",
      "Inflation vs Deflation: Inflation = price increases over time reducing purchasing power; Deflation = decrease in average prices increasing purchasing power.",
      "Four Causes of Inflation: (1) Demand-pull, (2) Cost-push (supply shock inflation), (3) Money supply growing faster than real GDP, (4) Wage-price spiral."
    ],
    "audioScript": [
      "Welcome to Engineering Economics, Module 7: Replacement Analysis, Finals Handout 1.",
      "First, know the two core roles: the Defender is the existing asset currently in use, and the Challenger is the proposed new replacement asset.",
      "There are four major reasons for replacement: First, physical impairment or deterioration. Second, altered requirements. Third, technology. Fourth, financing.",
      "There are six key factors in replacement studies: One, acceptance of past errors, because only future cash flows matter. Two, sunk costs. Three, existing asset value and the outsider viewpoint. Four, economic life of the challenger. Five, remaining life of the defender. Six, income tax considerations.",
      "Under the Outsider Viewpoint, also called the Opportunity Cost Approach, the Defender's total capital investment equals its Fair Market Value—its trade-in or second-hand value—plus any upgrade or repair cost needed to make it comparable to the challenger.",
      "Unamortized Value, or Book Loss, equals Book Value minus Market Value. Remember: this is a sunk cost, so it is irrelevant to the decision except for income tax purposes.",
      "Economic Life is the service life that minimizes the Equivalent Uniform Annual Cost, or E U A C, of owning and operating the asset. It is often shorter than physical or useful life. To decide between defender and challenger, choose the highest or least negative Present Worth, or the lowest E U A C.",
      "Finally, Inflation and Deflation. Inflation is a rise in prices over time that reduces purchasing power. Deflation is a decrease in average prices that increases purchasing power. The four causes of inflation are: Demand-pull, Cost-push—also called supply shock inflation—money supply growing faster than real G D P, and the wage-price spiral."
    ],
    "quiz": [
      {"q": "Under the Outsider Viewpoint, what is the Defender's capital investment?", "a": "Fair Market Value plus any upgrade/repair costs needed to match the challenger."},
      {"q": "Is Book Loss included in cash flow comparisons?", "a": "No — it is a sunk cost (irrelevant except for income tax)."}
    ]
  },
  {
    "id": "econ-08",
    "subject": "Engineering Economics",
    "quarter": "Final",
    "module": "08 Evaluating Projects with Benefit/Cost Ratio (08 Handout 1)",
    "formulas": [
      "Basic B/C = PW(B)/PW(C) = AW(B)/AW(C) = FW(B)/FW(C)",
      "Conventional B/C = (Benefits - Disbenefits) / Costs = (B - D) / C",
      "Modified B/C = (Benefits - Disbenefits - M&O Costs) / Initial Investment",
      "Decision Rule: Accept if B/C >= 1.0 | Reject if B/C < 1.0"
    ],
    "points": [
      "Public Sector Projects: Government-authorized, financed (taxes, bonds, fees), operated for public good at no profit; typically large, long-lived (30-50+ years), with lower interest rates than private projects.",
      "Benefits (B): Favorable consequences to the public.",
      "Costs (C): Monetary disbursements required of the government.",
      "Disbenefits (D): Negative consequences to the public.",
      "All cash flows must be converted to a common equivalent unit (PW, AW, or FW) before computing the B/C ratio.",
      "In the Modified B/C Ratio, salvage value is included in the denominator as a negative cost.",
      "Decision Rule: Accept if B/C >= 1.0; reject if B/C < 1.0. Both Conventional and Modified B/C ratios always yield the exact same accept/reject decision."
    ],
    "audioScript": [
      "Welcome to Engineering Economics, Module 8: Evaluating Projects with Benefit-Cost Ratio, Finals Handout 1.",
      "Public Sector Projects are government-authorized, financed through taxes, bonds, or fees, and operated for the public good at no profit. They are typically large, long-lived—30 to 50 years or more—with lower interest rates than private projects.",
      "Know the three definitions: Benefits, B, are favorable consequences to the public. Costs, C, are monetary disbursements required of the government. Disbenefits, D, are negative consequences to the public.",
      "Before calculating any Benefit-Cost ratio, always convert all cash flows to a common equivalent unit: Present Worth, Annual Worth, or Future Worth.",
      "Three formulas to memorize: First, Basic B over C equals Present Worth of benefits divided by Present Worth of costs—or Annual Worth over Annual Worth, or Future Worth over Future Worth.",
      "Second, Conventional B over C equals Benefits minus Disbenefits, all divided by Costs.",
      "Third, Modified B over C equals Benefits minus Disbenefits minus Maintenance and Operating costs, all divided by Initial Investment. Remember: salvage value goes in the denominator as a negative cost.",
      "Decision rule: If the Benefit-Cost ratio is greater than or equal to 1.0, accept the project. If it is less than 1.0, reject it. Both Conventional and Modified B over C ratios always give the exact same accept or reject decision."
    ],
    "quiz": [
      {"q": "Where does salvage value go in Modified B/C?", "a": "In the denominator as a negative cost."},
      {"q": "Decision threshold for B/C ratio?", "a": "Accept if B/C >= 1.0; reject if B/C < 1.0."}
    ]
  },
  {
    "id": "mss-05",
    "subject": "Mixed Signals & Sensors",
    "quarter": "Pre-final",
    "module": "05 Sensors and Actuators",
    "formulas": [
      "Sensitivity: S = dOutput / dInput",
      "Wheatstone Bridge Balance: R1 / R2 = R3 / R4",
      "RTD: R(T) = R0 * (1 + alpha * (T - T0))"
    ],
    "points": [
      "Sensors convert physical quantities (temp, pressure, light, strain, motion) into electrical signals.",
      "Temperature: Thermocouples (Seebeck effect), RTDs (platinum, high accuracy), Thermistors (NTC/PTC, high sensitivity).",
      "Position & Motion: Potentiometers, LVDT, Hall-effect sensors, optical encoders, accelerometers.",
      "Strain gauges measure deformation via resistance change in a Wheatstone bridge.",
      "Actuators convert electrical control signals into motion/force: DC, stepper, servo motors, valves, piezo."
    ],
    "quiz": [{"q": "What physical effect powers thermocouples?", "a": "The Seebeck effect."}]
  },
  {
    "id": "econ-05",
    "subject": "Engineering Economics",
    "quarter": "Pre-final",
    "module": "05 Depreciation",
    "formulas": [
      "Straight-Line: d_k = (B - SV) / N",
      "Declining Balance: d_k = R * BV_(k-1) | DDB: R = 2 / N",
      "SYD: d_k = ((N - k + 1) / (N*(N+1)/2)) * (B - SV)"
    ],
    "points": [
      "Depreciation allocates capital cost (B) over useful life (N) down to salvage value (SV).",
      "Book Value (BV) = B minus accumulated depreciation (not necessarily equal to market value).",
      "SL is uniform; DB/DDB and SYD are accelerated methods."
    ],
    "quiz": [{"q": "Double Declining Balance rate R?", "a": "R = 2 / N."}]
  },
  {
    "id": "econ-06",
    "subject": "Engineering Economics",
    "quarter": "Pre-final",
    "module": "06 Comparing Alternatives",
    "formulas": [
      "Capitalized Cost (infinite life): P = A / i",
      "Incremental IRR: Accept higher-cost option if delta_IRR >= MARR"
    ],
    "points": [
      "Compare mutually exclusive alternatives over a common study period (LCM of lives for PW, or directly via AW).",
      "MARR = Minimum Attractive Rate of Return; Do-Nothing (DN) is the baseline for revenue projects.",
      "Never rank mutually exclusive projects by standalone IRR — use Incremental IRR or PW/AW at MARR."
    ],
    "quiz": [{"q": "Easiest method for unequal asset lives?", "a": "Annual Worth (AW/EUAC) under repeatability."}]
  },
  {
    "id": "mss-03",
    "subject": "Mixed Signals & Sensors",
    "quarter": "Midterm",
    "module": "03 Digital-Analog and Analog-Digital Converters",
    "formulas": [
      "Resolution: V_LSB = V_ref / 2^n",
      "Nyquist Theorem: f_s >= 2 * f_max",
      "Ideal n-bit ADC SNR: 6.02*n + 1.76 dB"
    ],
    "points": [
      "DACs: Binary-Weighted Resistor and R-2R Ladder (uses only R and 2R).",
      "ADCs: Flash (fastest, 2^n - 1 comparators), SAR (balanced, n cycles), Dual-Slope (noise immune, DMMs), Sigma-Delta (high resolution via oversampling).",
      "Aliasing happens if f_s < 2*f_max; prevent with an anti-aliasing low-pass filter."
    ],
    "quiz": [{"q": "Fastest ADC architecture?", "a": "Flash ADC (2^n - 1 comparators)."}]
  },
  {
    "id": "mss-04",
    "subject": "Mixed Signals & Sensors",
    "quarter": "Midterm",
    "module": "04 Data Measurement and Acquisition",
    "formulas": [
      "DAQ Chain: Sensor -> Signal Conditioning -> MUX -> Sample & Hold -> ADC -> Processor"
    ],
    "points": [
      "Signal conditioning amplifies, filters, isolates, and linearizes raw sensor signals.",
      "Sample-and-Hold keeps analog voltage steady during ADC conversion.",
      "Metrics: Accuracy (closeness to true value), Precision (repeatability), Resolution, Linearity, Hysteresis."
    ],
    "quiz": [{"q": "Role of Sample-and-Hold?", "a": "Holds analog voltage constant during ADC conversion."}]
  },
  {
    "id": "econ-03",
    "subject": "Engineering Economics",
    "quarter": "Midterm",
    "module": "03 Application of Money-Time Relationships",
    "formulas": [
      "PW = sum(F_t * (1 + i)^(-t))",
      "IRR: i* where PW(i*) = 0",
      "Simple Payback = Initial Investment / Annual Net Cash Flow"
    ],
    "points": [
      "PW, FW, and AW are equivalent profitability measures at MARR.",
      "ERR solves multiple-IRR cases by reinvesting positive cash flows at MARR.",
      "Simple payback ignores time value of money; discounted payback incorporates MARR."
    ],
    "quiz": [{"q": "How is IRR defined?", "a": "The interest rate i* where PW(i*) = 0."}]
  },
  {
    "id": "econ-04",
    "subject": "Engineering Economics",
    "quarter": "Midterm",
    "module": "04 Dealing with Uncertainty",
    "formulas": [
      "Breakeven Quantity: Q_BE = FC / (p - v)",
      "Expected Value: E[X] = sum(x_i * P(x_i))"
    ],
    "points": [
      "Breakeven analysis finds volume where Total Revenue = Total Cost.",
      "Sensitivity analysis varies one uncertain variable at a time (spider/tornado charts).",
      "Scenario analysis evaluates Optimistic, Most Likely, and Pessimistic outcomes."
    ],
    "quiz": [{"q": "Breakeven quantity formula?", "a": "Q_BE = FC / (p - v)."}]
  },
  {
    "id": "mss-01",
    "subject": "Mixed Signals & Sensors",
    "quarter": "Prelim",
    "module": "01 Differential and Operational Amplifiers",
    "formulas": [
      "V_out = A_d * (V+ - V-)",
      "CMRR_dB = 20 * log10(A_d / A_cm)",
      "Slew Rate: SR = max |dV_out / dt|"
    ],
    "points": [
      "Ideal Op-Amp: Infinite A_OL, infinite Z_in, zero Z_out, infinite bandwidth, infinite CMRR.",
      "Golden Rules (negative feedback): Zero input current; virtual short (V+ = V-).",
      "Practical limits: Rail saturation (+/-V_CC), input offset voltage, bias current, slew rate."
    ],
    "quiz": [{"q": "Two golden rules of ideal op-amp with negative feedback?", "a": "Zero input current and V+ = V-."}]
  },
  {
    "id": "mss-02",
    "subject": "Mixed Signals & Sensors",
    "quarter": "Prelim",
    "module": "02 Applications of Op-Amp",
    "formulas": [
      "Inverting Amp: A_v = -R_f / R_in",
      "Non-Inverting Amp: A_v = 1 + (R_f / R_1)",
      "Voltage Follower: A_v = 1"
    ],
    "points": [
      "Inverting amp shifts phase 180 deg; Non-Inverting preserves phase with high Z_in.",
      "Voltage follower provides impedance matching with unity gain.",
      "Instrumentation amp (3 op-amps) gives high CMRR and high Z_in for sensor bridges; Schmitt triggers add hysteresis."
    ],
    "quiz": [{"q": "Non-inverting amplifier gain formula?", "a": "A_v = 1 + (R_f / R_1)."}]
  },
  {
    "id": "econ-01",
    "subject": "Engineering Economics",
    "quarter": "Prelim",
    "module": "01 Introduction to Engineering Economics",
    "formulas": [
      "Profit = Total Revenue - Total Cost",
      "Total Cost = Fixed Cost + Variable Cost"
    ],
    "points": [
      "Evaluates engineering alternatives by balancing technical performance and financial cost over time.",
      "Key Cost Types: Fixed, Variable, Incremental/Marginal, Sunk (past, ignore), Opportunity Cost (forgone next-best benefit)."
    ],
    "quiz": [{"q": "What is opportunity cost?", "a": "The forgone benefit of the next best alternative."}]
  },
  {
    "id": "econ-02",
    "subject": "Engineering Economics",
    "quarter": "Prelim",
    "module": "02 Money-Time Relationships and Equivalence",
    "formulas": [
      "Simple Interest: F = P * (1 + i * N)",
      "Compound Interest: F = P * (1 + i)^N",
      "Effective Annual Rate: i_eff = (1 + r / m)^m - 1",
      "Uniform Series: P = A * [((1+i)^N - 1) / (i*(1+i)^N)]"
    ],
    "points": [
      "Time Value of Money: Money today is worth more than the same amount later due to earning power.",
      "Use the effective interest rate matching the payment period when compounded m times per year.",
      "Cash Flow Diagrams: Upward arrows = inflows; downward arrows = outflows."
    ],
    "quiz": [{"q": "Effective annual rate formula?", "a": "i_eff = (1 + r / m)^m - 1."}]
  }
]"#
}

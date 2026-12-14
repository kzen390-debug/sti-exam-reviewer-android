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
      "Circuit Control Devices turn on, turn off, start, stop, or redirect current flow.",
      "Switch Contacts: Opening = break/open circuit; closing = make/complete circuit. Symbols: NC, NO, limit, foot, pressure, level, temperature-actuated, flow, selector.",
      "Categories: Manual (light/ignition/TV selector), Automatic (thermostat/distributor), Multicontact (controls multiple circuits).",
      "Poles (input terminals) & Throws (output terminals): SPST (1 in, 1 out), SPDT (1 in, 2 out: high/low beams), MPMT/Gang Switch (multiple poles & throws, parallel movable contacts).",
      "Time Delay Switch: Heating element + NC bimetal strip; bends to open contacts when heated; stays open while hot.",
      "Flasher: Same as time delay, except opening cuts power to heater so it cools, re-closes, and repeats.",
      "Rotary & Wafer Switches: Circular/semicircular contacts; wafer switch mounts contacts on wafers on a shaft.",
      "Solenoids: Electromagnetic switch converting current into mechanical motion. Pulling Type (soft iron bar pulled in); Push/Pull Type (permanent magnet core; reversing current pulls or pushes).",
      "Relays: Small current controls larger current (iron core, coil, movable armature). Key difference vs Solenoid: Relay has NO movable core (plunger).",
      "Power Relays (Contactors) switch large power; Control Relays control low-power circuits or other relays.",
      "Relay Contact Forms: Form A = MAKE | Form B = BREAK | Form C = BREAK-MAKE | Form D = MAKE-BEFORE-BREAK | Form E = BREAK-MAKE BEFORE-BREAK.",
      "Rheostat: Two-connection, wire-wound high-wattage variable resistor for high-current loads (higher power rating).",
      "SCR (Silicon-Controlled Rectifier): 4-layer (NPNP/PNPN) solid-state device with Anode, Gate, Cathode.",
      "SCR OFF (Forward-Blocking): Anode (+), Gate (0V), Cathode (-); J1 & J3 forward-biased, J2 reverse-biased.",
      "SCR ON (Conducting): Triggered when V_AK > avalanche voltage OR positive Gate pulse breaks down J2. Stays ON without gate; turns OFF only if I_A < I_H."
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
      "Defender = existing asset in use; Challenger = proposed new replacement asset.",
      "4 Major Reasons for Replacement: (1) Physical impairment/deterioration, (2) Altered requirements, (3) Technology, (4) Financing.",
      "6 Factors in Replacement Studies: (1) Acceptance of past errors (only future cash flows matter), (2) Sunk costs, (3) Existing asset value & outsider viewpoint, (4) Economic life of challenger, (5) Remaining life of defender, (6) Income tax considerations.",
      "Outsider Viewpoint (Opportunity Cost): Defender investment = Fair Market Value + upgrades needed to match challenger.",
      "Book Loss (Book Value - Market Value) is a sunk cost and irrelevant except for income tax purposes.",
      "Economic Life minimizes EUAC of owning and operating the asset (often shorter than physical life).",
      "Inflation = rising prices reducing purchasing power; Deflation = falling prices increasing purchasing power.",
      "4 Causes of Inflation: (1) Demand-pull, (2) Cost-push (supply shock), (3) Money supply growing faster than real GDP, (4) Wage-price spiral."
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
      "Conventional B/C = (B - D) / C",
      "Modified B/C = (B - D - M&O) / Initial Investment",
      "Decision Rule: Accept if B/C >= 1.0 | Reject if B/C < 1.0"
    ],
    "points": [
      "Public Sector Projects: Government-authorized, financed (taxes, bonds, fees), operated for public good at no profit; large, long-lived (30-50+ yrs), lower interest rates.",
      "Benefits (B) = favorable public consequences; Costs (C) = government disbursements; Disbenefits (D) = negative public consequences.",
      "Convert all cash flows to a common equivalent unit (PW, AW, or FW) first.",
      "In Modified B/C, salvage value is included in the denominator as a negative cost.",
      "Conventional and Modified B/C always yield the same accept/reject decision (accept if B/C >= 1.0)."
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

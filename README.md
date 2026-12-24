# Introduction

TRACTOR Public Use Language Lab (PULL) has created challenges and products in the assistance of the DARPA TRACTOR program by facilitating public interaction with the translation tools.

This repo archives all of the information products and results from the TRACTOR PULL.

# Background

The DARPA TRACTOR (Translating All C To Rust) program was a major research effort in automated code translation aimed at fundamentally changing how legacy, memory-unsafe software is modernized.

The program sought not only functional correctness, but also improved safety guarantees, competitive performance, and code quality that supports long-term maintenance and evolution.

# Special Thanks

As part of the PULL Hackathon, the following public participants worked to collect and prepare examples of complex, difficult, interesting, and weird real-world libraries.

This helped explore the capabilities and limitations of different translation approaches, and produced some very interesting results.

* [Drake Morgan](./submitted_excerpts/drake/)
* [Evelyn Hall](./submitted_excerpts/evelyn/underhanded-c/)
* [Rylie Kreibach](./submitted_excerpts/rylie/DARPA/DARPA/)
* Jesse Morris
* Wesley Baldwin

# C to Rust Translator Teams and Approaches

The following performer teams created automated C to Rust translators to convert legacy C code into Rust as part of the TRACTOR program.

* Aarno Labs
* Galois
* University of Washington
* Intel
* University of Wisconsin
* Yale University

You can read more in the [Performer Summaries](./reports/Performer%20Summaries%20for%20PULL%20Challenges.pdf).

# Translation Performance on Small Excerpts

The PULL Hackathon produced several small, isolated, yet difficult excerpts that were run through the different translators. This list includes publicly available obfuscated and/or complex C programs.

* Box3d
* cesmoak - Fortran Converter
* endoh2 - Lightning Generator
* Losing My Luggage
* tompng - Ocean Wave Sound Generator

The translation artifacts can be viewed in [the repository](./translated_excerpts/).

# Benchmarking Portfolio for Large Programs

In addition to the smaller excerpts, the PULL challenge identified a broader list of translation projects that would be difficult to translate. These projects have been identified and [documented here](./reports/Fall%20Hackathon%20Profiles.pdf).

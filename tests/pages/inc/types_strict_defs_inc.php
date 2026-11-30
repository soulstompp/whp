<?php declare(strict_types=1);
function sd_i(int $x) { return $x; }
function sd_r(): int { return "5"; }
function sd_call_cd() { return cd_i("5"); }
function sd_strlen() { return strlen(5); }
// sd_closure: milestone 8's, in types_strict_defs_m8_inc.php
function sd_cb() { return array_map('cd_i', ["5"]); }

<?php
function cd_i(int $x) { return $x; }
function cd_r(): int { return "5"; }
function cd_call_sd() { return sd_i("5"); }
function cd_strlen() { return strlen(5); }
// cd_closure: milestone 8's, in types_coercive_defs_m8_inc.php

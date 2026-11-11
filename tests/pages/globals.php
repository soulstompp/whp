<?php
$x = 1;
function w() { $GLOBALS['x'] = 5; }
function r() { return $GLOBALS['x']; }
function nw() { $GLOBALS['newg'] = "n" . 2; }
function ap() { $GLOBALS['l'][] = count($GLOBALS['l'] ?? []); }
function cat() { $GLOBALS['s'] .= "c"; }
function incg() { $GLOBALS['x']++; }
function un() { unset($GLOBALS['gone']); }
function is() { return isset($GLOBALS['x']) ? "y" : "n"; }
function dyn($k) { $GLOBALS[$k] = $k . "!"; }
function rf() { $r = &$GLOBALS['x']; $r = 77; }
function bindg() { $loc = "bound"; $GLOBALS['bg'] = &$loc; }
w(); echo "1: ", $x, "\n";
echo "2: ", r(), "\n";
nw(); echo "3: ", $newg, "\n";
ap(); ap(); echo "4: ", implode(",", $l), "\n";
$s = ""; cat(); cat(); echo "5: ", $s, "\n";
incg(); echo "6: ", $x, "\n";
$gone = 1; un(); echo "7: ", isset($gone) ? "set" : "unset", "\n";
echo "8: ", is(), "\n";
dyn("dk"); echo "9: ", $dk, "\n";
rf(); echo "10: ", $x, "\n";
bindg(); echo "11: ", $bg, "\n";
echo "12: ", $GLOBALS['x'], "\n";
$GLOBALS['top'] = 3; echo "13: ", $top, "\n";
echo "15: ", $GLOBALS['missing'] ?? "dflt", "\n";
function lx() { $x = "local"; return $GLOBALS['x']; } echo "16: ", lx(), "\n";
$GLOBALS['x'] += 3; echo "17: ", $x, "\n";
$GLOBALS['arr']['a']['b'] = 1; echo "18: ", $arr['a']['b'], "\n";

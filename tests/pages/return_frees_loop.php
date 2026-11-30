<?php
// A `return` lets go of what the loops around it hold while its frame still runs, after the
// `finally` of each try statement it leaves: a destructor that runs then is in a trace at the
// return, and a throw out of it is the try statements' around the loop, never one inside it.
class bar { public $y; function __destruct() { echo "bar gone\n"; } }
class thr { public $y; function __destruct() { echo "thr gone\n"; throw new Exception("d"); } }
function f() {
    foreach (new thr as $y) {
        return 1;
    }
}
try { f(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
function g() {
    $b = new thr;
    return 1;
}
try { g(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { $b = new thr; $b = null; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { foreach (new thr as $y) { break; } } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
function k() {
    foreach (new thr as $y) {
        try { return 1; } catch (Exception $e) { echo "caught in k\n"; } finally { echo "finally in k\n"; }
    }
}
try { k(); } catch (Exception $e) { echo "caught outside k: ", $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
function m() {
    try {
        foreach (new thr as $y) { return 1; }
    } catch (Exception $e) { echo "caught in m\n"; }
}
try { var_dump(m()); } catch (Exception $e) { echo "caught outside m\n"; }
function n() {
    try {
        foreach (new thr as $y) { return 1; }
    } finally { echo "finally in n\n"; }
}
try { var_dump(n()); } catch (Exception $e) { echo "caught outside n\n"; }
function p() {
    try {
        foreach (new bar as $y) { return 1; }
    } finally { echo "finally in p\n"; }
}
var_dump(p());
function q() {
    foreach (new bar as $y) {
        try { return 1; } finally { echo "finally in q\n"; }
    }
}
var_dump(q());
function r() {
    try {
        foreach (new thr as $y) { return 1; }
    } catch (Exception $e) { echo "caught in r\n"; } finally { echo "finally in r\n"; }
    return 2;
}
var_dump(r());
function s() {
    foreach ([1, 2] as $i) {
        foreach (new bar as $y) {
            try { return $i; } catch (Exception $e) {}
        }
    }
}
var_dump(s());
echo "done\n";

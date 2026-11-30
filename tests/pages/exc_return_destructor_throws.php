<?php
// A return out of loops, through switches and finallys, where letting go of a foreach's object
// throws: every loop is left before the call's variables, and a try still around the return
// takes the throw.
class A { public $x = 1; function __destruct() { echo "dtor A\n"; throw new Exception("A"); } }
class D { public $x = 1; function __construct(public $n) {} function __destruct() { echo "dtor {$this->n}\n"; } }
function r1() {
    try {
        foreach ([new stdClass] as $x) {
            foreach (new A as $a) {
                foreach ([new stdClass] as $y) {
                    try { return $a; } catch (Exception $e) { echo "exception1\n"; }
                }
            }
        }
    } catch (Exception $e) { echo "exception2\n"; }
    return "late";
}
var_dump(r1());
function r2() {
    foreach ([1, 2] as $i) {
        try {
            foreach (new A as $v) { return $i; }
        } catch (Exception $e) { echo "c $i\n"; }
        echo "after $i\n";
    }
    return "end";
}
var_dump(r2());
function r3() {
    try {
        foreach (new A as $v) {
            switch ($v) { case 1: return 5; }
        }
    } catch (Exception $e) { echo "c3\n"; return 6; }
}
var_dump(r3());
function r4() {
    foreach ([1] as $_) {
        try {
            switch (new A) { default: break 2; }
        } catch (Exception $e) { echo "c4\n"; }
        echo "loop4\n";
    }
    echo "end4\n";
}
r4();
function r5() {
    foreach (new D("outer") as $v) {
        switch (new D("subject")) {
            default:
                foreach (new D("inner") as $w) {
                    try { return "r5"; } finally { echo "f5\n"; }
                }
        }
    }
}
var_dump(r5());
function r6() {
    foreach (new D("o6") as $v) {
        switch (new D("s6")) {
            default:
                foreach (new D("i6") as $w) { return "r6"; }
        }
    }
}
var_dump(r6());
function r7() {
    try {
        foreach (new A as $v) {
            try { throw new Error("e"); } finally { return 3; }
        }
    } catch (Exception $e) { echo "c7\n"; return 4; }
}
var_dump(r7());
function g() {
    try {
        foreach (new A as $v) { yield 1; return 2; }
    } catch (Exception $e) { echo "cg\n"; yield 9; }
}
foreach (g() as $k => $x) var_dump($x);
echo "end\n";

<?php
// A break or continue out of several loops, through a finally, where letting go of a foreach's
// object throws: a try the jump has left takes no throw from what it lets go after.
class A {
    public $a = 1;
    public $b = 2;
    function __destruct() { echo "dtor\n"; throw new Exception; }
}

function break_two() {
    foreach ([0] as $_) {
        foreach (new A as $value) {
            try {
                break 2;
            } catch (Exception $e) {
                echo "catch\n";
            } finally {
                echo "finally\n";
            }
        }
    }
}
try { break_two(); } catch (Exception $e) { echo "outer catch\n"; }

function break_two_caught_between() {
    foreach ([0] as $_) {
        try {
            foreach (new A as $value) {
                try {
                    break 2;
                } catch (Exception $e) {
                    echo "catch1\n";
                } finally {
                    echo "finally1\n";
                }
            }
        } catch (Exception $e) {
            echo "catch2\n";
        } finally {
            echo "finally2\n";
        }
    }
    echo "after\n";
}
break_two_caught_between();

function continue_two() {
    foreach ([1] as $_) {
        try {
            foreach (new A as $v) {
                try { continue 2; } finally { echo "f1\n"; }
            }
        } catch (Exception $e) { echo "c2\n"; }
        echo "body end\n";
    }
    echo "continue_two end\n";
}
continue_two();

function out_of_a_switch() {
    foreach ([1] as $_) {
        try {
            switch (new A) {
                default:
                    try { break 2; } catch (Exception $e) { echo "c1\n"; } finally { echo "f1\n"; }
            }
        } catch (Exception $e) { echo "c2\n"; }
        echo "loop end\n";
    }
    echo "switch end\n";
}
out_of_a_switch();

function through_two_finallys() {
    try {
        foreach ([1] as $_) {
            try {
                foreach (new A as $v) {
                    try { break 2; } finally { echo "f1\n"; }
                }
            } finally { echo "f2\n"; }
        }
    } catch (Exception $e) { echo "c3\n"; }
    echo "end\n";
}
through_two_finallys();

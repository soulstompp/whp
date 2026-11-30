<?php
// A constructor that throws, called by a `new` written over lines: its frame is on the line of
// the class.
class A {
    public function __construct() {
        throw new Exception();
    }
}

new
    A
    ();

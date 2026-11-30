<?php
// A throw inside a call call_user_func() makes, given a spread: PHP's trace shows the call of
// call_user_func() with the arguments it was given, which whp does not keep.
function g($a) {
    throw new Exception("g"); // refused here
}
try { call_user_func('g', ...[1]); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }

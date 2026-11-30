<?php
// `@include` silences the included page's top-level code; a function it declares warns again
// when called without one, and is silent called under one.
@include 'inc/w_inc.php';
echo "--\n";
inc_fn();
@inc_fn();
var_dump(error_get_last()['line']);
include 'inc/w_inc.php';
echo "end\n";

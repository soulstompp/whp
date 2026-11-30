<?php
$x = $inc_undef;
if (!function_exists('inc_fn')) {
    function inc_fn() {
        return $fn_undef;
    }
}

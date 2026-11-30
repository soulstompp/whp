<?php
include __DIR__ . '/inc/f9_battery.php';
f9_shutdown();
register_shutdown_function(function () {
    error_reporting(E_ALL & ~E_COMPILE_ERROR);
    trigger_error('not said', E_USER_ERROR);
});
include __DIR__ . '/inc/f9_abstract.php';

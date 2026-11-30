<?php
include __DIR__ . '/inc/f9_battery.php';
set_error_handler(function ($n, $s) { echo "  handler set before $n $s\n"; return true; });
f9_shutdown();
function load() { include __DIR__ . '/inc/f9_dup.php'; }
load();

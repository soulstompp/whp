<?php
include __DIR__ . '/inc/f9_battery.php';
f9_shutdown();
ini_set('memory_limit', '8M');
$s = str_repeat('x', 20000000);

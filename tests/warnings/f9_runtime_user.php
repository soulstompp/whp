<?php
include __DIR__ . '/inc/f9_battery.php';
f9_shutdown();
trigger_error('boom', E_USER_ERROR);

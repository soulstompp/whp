<?php
// $_SERVER named only in an included page.
echo implode(',', array_keys($GLOBALS)), "\n";
include __DIR__ . '/sub/inc_server.inc';
echo implode(',', array_keys($GLOBALS)), "\n";

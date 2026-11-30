<?php
// $GLOBALS's keys on a served page that names $_REQUEST, $_ENV and $_SERVER in that order, read before they are used.
echo implode(',', array_keys($GLOBALS)), "\n";
$x = [count($_REQUEST), count($_ENV) > 0, count($_SERVER) > 0];
echo implode(',', array_keys($GLOBALS)), "\n";

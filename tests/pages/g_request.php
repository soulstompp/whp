<?php
// $GLOBALS's keys on a page that names $_REQUEST, $_ENV and $_SERVER, in that order, after it reads them.
var_dump(array_keys($GLOBALS));
$x = [$_REQUEST, $_ENV, $_SERVER];
var_dump(array_keys($GLOBALS));

<?php
// $GLOBALS's keys on a page that names $_ENV after it reads them.
var_dump(array_keys($GLOBALS));
var_dump(count($_ENV) > 0);

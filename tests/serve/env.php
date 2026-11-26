<?php
// $_ENV and the keys of $_SERVER under php -S.
var_dump($_ENV);
echo implode(',', array_keys($_SERVER)), "\n";

<?php
// Every request superglobal, dumped whole, as php -S fills them.
echo "-- _SERVER\n"; var_dump($_SERVER);
echo "-- _GET\n"; var_dump($_GET);
echo "-- _POST\n"; var_dump($_POST);
echo "-- _COOKIE\n"; var_dump($_COOKIE);
echo "-- _FILES\n"; var_dump($_FILES);
echo "-- _REQUEST\n"; var_dump($_REQUEST);
echo "-- GLOBALS\n"; echo implode(',', array_keys($GLOBALS)), "\n";

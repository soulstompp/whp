<?php
echo implode(",", array_keys($GLOBALS)), "\n";
echo "SERVER ", count($_SERVER) > 0 ? "made" : "empty", " ENV ", count($_ENV) > 0 ? "made" : "empty", " GET ", json_encode($_GET), " POST ", json_encode($_POST), " COOKIE ", json_encode($_COOKIE), "\n";
echo "REQUEST ", json_encode($_REQUEST), "\n";
foreach ($_FILES as $k => $f) echo "FILE $k error ", $f['error'], " size ", $f['size'], "\n";

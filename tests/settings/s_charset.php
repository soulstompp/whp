<?php
echo htmlspecialchars("caf\xe9 <&>"), "|", htmlspecialchars("\xc3\xa9", ENT_QUOTES, ''), "|", htmlspecialchars("\xe9", ENT_QUOTES, 'UTF-8'), "\n";
var_dump(ini_get('default_charset'), ini_set('default_charset', 'UTF-8'));
echo htmlspecialchars("caf\xe9"), "\n";
var_dump(ini_set('default_mimetype', 'text/plain'), ini_get('default_mimetype'));

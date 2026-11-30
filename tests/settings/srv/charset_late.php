<?php
echo "before\n";
ini_set('default_charset', 'ISO-8859-1');
echo htmlspecialchars("caf\xe9"), "\n";

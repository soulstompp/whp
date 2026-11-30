<?php
// A class of an extension whp lacks is refused by its name and its extension's.
echo "before\n";
$db = new PDO("sqlite::memory:"); // refused here
echo get_class($db), "\n";

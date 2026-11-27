<?php
// A class of an extension whp lacks, named by a string.
echo "before\n";
$c = "SimpleXMLElement";
$x = new $c("<a/>"); // refused here

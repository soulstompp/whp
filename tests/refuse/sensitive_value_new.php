<?php
// A SensitiveParameterValue made by the page: whp makes one only in a trace's arguments, and
// keeps nothing of what it hides.
echo "before\n";
$v = new SensitiveParameterValue("secret"); // refused at line 5
var_dump($v->getValue());

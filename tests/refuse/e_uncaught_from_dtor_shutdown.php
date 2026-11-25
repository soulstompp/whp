<?php
class T { function __destruct() { echo "dtor\n"; throw new Exception("from destructor"); } }
$t = new T;
echo "end of script\n";

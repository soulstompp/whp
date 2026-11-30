<?php
echo "before\n";
var_dump(strlen(mhash_keygen_s2k(1, "password", "salt", 8))); // refused here

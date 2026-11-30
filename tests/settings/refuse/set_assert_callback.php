<?php
echo "before\n";
ini_set("assert.callback", "strlen"); // refused here
echo "after\n";

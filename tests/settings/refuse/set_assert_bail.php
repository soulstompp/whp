<?php
echo "before\n";
var_dump(assert_options(ASSERT_BAIL, 1)); // refused here
echo "after\n";

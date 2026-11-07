<?php
// round past 2^51: x shifted to its place reaches 2^51, where whp has not read PHP's rule.
var_dump(round(7.95622925385624e2, 13)); // refused here

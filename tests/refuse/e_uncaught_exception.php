<?php
echo "before\n";
throw new Exception("boom");
echo "never\n";

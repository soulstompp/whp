<?php
function v($x) { return var_export($x, true); }
echo "24: "; json_encode("\xff"); try { json_encode(1, JSON_THROW_ON_ERROR); } catch (JsonException $e) {} echo json_last_error(), " "; try { json_encode("\xff", JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo $e->getCode(), " ", $e->getMessage(); } echo " ", json_last_error(), "\n"; // refused here

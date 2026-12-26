# Methods: types

## QuantileType::from_number

Maps the number 1 to 9 to the `QuantileType` variant (Hyndman and Fan numbering); any other number gives `None`.

## QuantileType::number

The inverse map: variant to its number 1 to 9. A round trip test covers all nine.

use exprimo::Evaluator;
use serde_json::Value;
use std::collections::HashMap;

#[cfg(feature = "logging")]
use scribe_rust::Logger;

#[test]
fn test_parentheses_expression() {
    let mut context = HashMap::new();
    context.insert(
        "income".to_string(),
        Value::Number(serde_json::Number::from_f64(1000.0).unwrap()),
    );
    context.insert(
        "expenses".to_string(),
        Value::Number(serde_json::Number::from_f64(300.0).unwrap()),
    );
    context.insert(
        "tax_percent".to_string(),
        Value::Number(serde_json::Number::from_f64(20.0).unwrap()),
    );

    #[cfg(feature = "logging")]
    let logger = Logger::default();

    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );

    let expression = "(income - expenses) * (1 + tax_percent / 100)";
    let result = evaluator.evaluate(expression).unwrap();

    assert_eq!(
        result,
        Value::Number(serde_json::Number::from_f64(840.0).unwrap())
    );
}
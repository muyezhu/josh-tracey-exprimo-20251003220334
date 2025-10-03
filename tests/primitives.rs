use exprimo::Evaluator;
use serde_json::json;
use std::collections::HashMap;

#[cfg(feature = "logging")]
use scribe_rust::Logger;

#[cfg(test)]
#[test]
fn test_primitives() {
    let context = HashMap::new();

    #[cfg(feature = "logging")]
    let logger = Logger::default();

    let evaluator = Evaluator::new(
        context,
        HashMap::new(), // custom_functions
        #[cfg(feature = "logging")]
        logger,
    );

    let expr1 = "1/2";
    let res1 = evaluator.evaluate(&expr1).unwrap();

    assert_eq!(res1, 0.5);
}

#[test]
fn test_grouping_expression_evaluation() {
    let mut context = HashMap::new();
    context.insert("income".to_string(), json!(1000));
    context.insert("expenses".to_string(), json!(250));
    context.insert("tax_percent".to_string(), json!(10));

    #[cfg(feature = "logging")]
    let logger = Logger::default();

    let evaluator = Evaluator::new(
        context,
        HashMap::new(), // custom_functions
        #[cfg(feature = "logging")]
        logger,
    );

    let expr = "(income - expenses) * (1 + tax_percent / 100)";
    let result = evaluator.evaluate(expr).unwrap();

    let result_number = result
        .as_f64()
        .expect("Expected the grouped expression to evaluate to a number");
    let expected = 825.0_f64;
    let tolerance = 1e-9_f64;
    assert!(
        (result_number - expected).abs() < tolerance,
        "Unexpected result: {}",
        result_number
    );
}

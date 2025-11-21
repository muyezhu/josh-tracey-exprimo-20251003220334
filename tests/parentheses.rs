use exprimo::Evaluator;
use std::collections::HashMap;

#[cfg(feature = "logging")]
use scribe_rust::Logger;

#[test]
fn test_simple_parentheses() {
    let context = HashMap::new();
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    // Test basic parentheses
    assert_eq!(evaluator.evaluate("(5 + 3)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(8.0).unwrap()));
    assert_eq!(evaluator.evaluate("(10 - 5)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(5.0).unwrap()));
    assert_eq!(evaluator.evaluate("(4 * 3)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(12.0).unwrap()));
    assert_eq!(evaluator.evaluate("(20 / 4)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(5.0).unwrap()));
}

#[test]
fn test_parentheses_precedence() {
    let context = HashMap::new();
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    // Test that parentheses override normal precedence
    assert_eq!(evaluator.evaluate("2 + 3 * 4").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(14.0).unwrap())); // Normal: 2 + 12 = 14
    assert_eq!(evaluator.evaluate("(2 + 3) * 4").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(20.0).unwrap())); // With parens: 5 * 4 = 20
    
    assert_eq!(evaluator.evaluate("10 - 6 / 2").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(7.0).unwrap())); // Normal: 10 - 3 = 7
    assert_eq!(evaluator.evaluate("(10 - 6) / 2").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(2.0).unwrap())); // With parens: 4 / 2 = 2
}

#[test]
fn test_nested_parentheses() {
    let context = HashMap::new();
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    // Test nested parentheses
    assert_eq!(evaluator.evaluate("((5 + 3))").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(8.0).unwrap()));
    assert_eq!(evaluator.evaluate("((2 + 3) * (4 + 1))").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(25.0).unwrap())); // 5 * 5 = 25
    assert_eq!(evaluator.evaluate("(10 + (5 * 2))").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(20.0).unwrap())); // 10 + 10 = 20
    assert_eq!(evaluator.evaluate("((10 + 5) * (2 + 3))").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(75.0).unwrap())); // 15 * 5 = 75
}

#[test]
fn test_deeply_nested_parentheses() {
    let context = HashMap::new();
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );

    assert_eq!(evaluator.evaluate("((((((((((((((((1+1))))))))))))))))").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(2.0).unwrap()));
}

#[test]
fn test_empty_parentheses() {
    let context = HashMap::new();
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();

    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );

    assert!(evaluator.evaluate("()").is_err(), "Expected error from empty parentheses");
}

#[test]
fn test_parentheses_with_variables() {
    let mut context = HashMap::new();
    context.insert("a".to_string(), serde_json::Value::Number(10.into()));
    context.insert("b".to_string(), serde_json::Value::Number(5.into()));
    context.insert("c".to_string(), serde_json::Value::Number(2.into()));
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    assert_eq!(evaluator.evaluate("(a + b) * c").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(30.0).unwrap())); // (10 + 5) * 2 = 30
    assert_eq!(evaluator.evaluate("a + (b * c)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(20.0).unwrap())); // 10 + (5 * 2) = 20
    assert_eq!(evaluator.evaluate("(a - b) / (c + 3)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(1.0).unwrap())); // (10 - 5) / (2 + 3) = 5 / 5 = 1
}

#[test]
fn test_complex_expression_with_parentheses() {
    let mut context = HashMap::new();
    context.insert("income".to_string(), serde_json::Value::Number(100.into()));
    context.insert("expenses".to_string(), serde_json::Value::Number(30.into()));
    context.insert("tax_percent".to_string(), serde_json::Value::Number(10.into()));
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    // Test the specific example from the user
    assert_eq!(
        evaluator.evaluate("(income - expenses) * (1 + tax_percent / 100)").unwrap(), 
        serde_json::Value::Number(serde_json::Number::from_f64(77.0).unwrap())
    ); // (100 - 30) * (1 + 10/100) = 70 * 1.1 = 77
}

#[test]
fn test_parentheses_with_unary_operators() {
    let mut context = HashMap::new();
    context.insert("x".to_string(), serde_json::Value::Number(5.into()));
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    assert_eq!(evaluator.evaluate("-(5 + 3)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(-8.0).unwrap()));
    assert_eq!(evaluator.evaluate("+(5 + 3)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(8.0).unwrap()));
    assert_eq!(evaluator.evaluate("!!(5 > 3)").unwrap(), serde_json::Value::Bool(true));
    assert_eq!(evaluator.evaluate("(-x) * 2").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(-10.0).unwrap()));
}

#[test]
fn test_parentheses_with_boolean_expressions() {
    let mut context = HashMap::new();
    context.insert("a".to_string(), serde_json::Value::Bool(true));
    context.insert("b".to_string(), serde_json::Value::Bool(false));
    context.insert("c".to_string(), serde_json::Value::Bool(true));
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    assert_eq!(evaluator.evaluate("a && (b || c)").unwrap(), serde_json::Value::Bool(true)); // true && (false || true) = true
    assert_eq!(evaluator.evaluate("(a && b) || c").unwrap(), serde_json::Value::Bool(true)); // (true && false) || true = true
    assert_eq!(evaluator.evaluate("!(a && b)").unwrap(), serde_json::Value::Bool(true)); // !(true && false) = true
    assert_eq!(evaluator.evaluate("(a || b) && (c || b)").unwrap(), serde_json::Value::Bool(true)); // (true || false) && (true || false) = true
}

#[test]
fn test_parentheses_with_comparisons() {
    let mut context = HashMap::new();
    context.insert("x".to_string(), serde_json::Value::Number(10.into()));
    context.insert("y".to_string(), serde_json::Value::Number(5.into()));
    context.insert("z".to_string(), serde_json::Value::Number(15.into()));
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    assert_eq!(evaluator.evaluate("(x > y) && (x < z)").unwrap(), serde_json::Value::Bool(true)); // (10 > 5) && (10 < 15) = true
    assert_eq!(evaluator.evaluate("x > (y + 3)").unwrap(), serde_json::Value::Bool(true)); // 10 > (5 + 3) = 10 > 8 = true
    assert_eq!(evaluator.evaluate("(x + y) == z").unwrap(), serde_json::Value::Bool(true)); // (10 + 5) == 15 = true
}

#[test]
fn test_parentheses_with_conditional() {
    let mut context = HashMap::new();
    context.insert("a".to_string(), serde_json::Value::Number(10.into()));
    context.insert("b".to_string(), serde_json::Value::Number(20.into()));
    
    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );
    
    // Test parentheses in different parts of conditional expression
    assert_eq!(
        evaluator.evaluate("(a > 5) ? (a + b) : (a - b)").unwrap(), 
        serde_json::Value::Number(serde_json::Number::from_f64(30.0).unwrap())
    ); // (10 > 5) ? (10 + 20) : (10 - 20) = true ? 30 : -10 = 30
    
    assert_eq!(
        evaluator.evaluate("(a < 5) ? (a * 2) : (b / 2)").unwrap(), 
        serde_json::Value::Number(serde_json::Number::from_f64(10.0).unwrap())
    ); // (10 < 5) ? (10 * 2) : (20 / 2) = false ? 20 : 10 = 10
}

#[test]
fn test_malformed_parentheses() {
    let context = HashMap::new();

    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );

    assert!(evaluator.evaluate("(").is_err(), "Unclosed parenthesis should error");
    assert!(evaluator.evaluate("()").is_err(), "Empty parentheses should error");
}

#[test]
fn test_whitespace() {
    let context = HashMap::new();

    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );

    assert_eq!(evaluator.evaluate("(  5  +  3  )").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(8.0).unwrap()));
}

#[test]
fn test_atomic_values() {
    let context = HashMap::new();

    #[cfg(feature = "logging")]
    let logger = Logger::default();
    
    let evaluator = Evaluator::new(
        context,
        HashMap::new(),
        #[cfg(feature = "logging")]
        logger,
    );

    let result = evaluator.evaluate("10").unwrap();
    let val = result.as_f64().expect("Expected a numeric result");
    assert!((val - 10.0).abs() < 1e-9);

    assert_eq!(evaluator.evaluate("(42)").unwrap(), serde_json::Value::Number(serde_json::Number::from_f64(42.0).unwrap()));
}

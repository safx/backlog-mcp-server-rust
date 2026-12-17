use backlog_domain_models::{IssueTypeColor, ParseColorError, StatusColor};

#[test]
fn issue_type_palette() -> serde_json::Result<()> {
    use IssueTypeColor::*;
    let expected = [
        (Red, "red", "#e30000"),
        (DarkRed, "dark-red", "#990000"),
        (Purple, "purple", "#934981"),
        (Violet, "violet", "#814fbc"),
        (Blue, "blue", "#2779ca"),
        (Teal, "teal", "#007e9a"),
        (Green, "green", "#7ea800"),
        (Orange, "orange", "#ff9200"),
        (Pink, "pink", "#ff3265"),
        (Gray, "gray", "#666665"),
    ];
    assert_eq!(
        IssueTypeColor::all_colors(),
        expected.map(|(color, _, _)| color)
    );
    assert_eq!(
        IssueTypeColor::all_names(),
        expected.map(|(_, name, _)| name)
    );
    assert_eq!(
        IssueTypeColor::all_hex_codes(),
        expected.map(|(_, _, hex)| hex)
    );
    for (color, name, hex) in expected {
        assert_eq!(color.name(), name);
        assert_eq!(color.as_hex(), hex);
        assert_eq!(color.to_string(), hex);
        assert_eq!(name.parse(), Ok(color));
        assert_eq!(hex.parse(), Ok(color));
        assert_eq!(serde_json::to_value(color)?, hex);
        assert_eq!(serde_json::from_value::<IssueTypeColor>(hex.into())?, color);
        assert!(serde_json::from_value::<IssueTypeColor>(name.into()).is_err());
    }
    for input in ["invalid", "#000000", "RED", " red", "#ea2c00", "#E30000"] {
        assert_eq!(
            input.parse::<IssueTypeColor>(),
            Err(ParseColorError::new(
                input,
                "issue type",
                "red, dark-red, purple, violet, blue, teal, green, orange, pink, gray"
            ))
        );
    }
    Ok(())
}

#[test]
fn status_palette() -> serde_json::Result<()> {
    use StatusColor::*;
    let expected = [
        (Red, "red", "#ea2c00"),
        (Coral, "coral", "#e87758"),
        (Pink, "pink", "#e07b9a"),
        (LightPurple, "light-purple", "#868cb7"),
        (Blue, "blue", "#3b9dbd"),
        (Green, "green", "#4caf93"),
        (LightGreen, "light-green", "#b0be3c"),
        (Orange, "orange", "#eda62a"),
        (Magenta, "magenta", "#f42858"),
        (DarkGray, "dark-gray", "#393939"),
    ];
    assert_eq!(
        StatusColor::all_colors(),
        expected.map(|(color, _, _)| color)
    );
    assert_eq!(StatusColor::all_names(), expected.map(|(_, name, _)| name));
    assert_eq!(
        StatusColor::all_hex_codes(),
        expected.map(|(_, _, hex)| hex)
    );
    for (color, name, hex) in expected {
        assert_eq!(color.name(), name);
        assert_eq!(color.as_hex(), hex);
        assert_eq!(color.to_string(), hex);
        assert_eq!(name.parse(), Ok(color));
        assert_eq!(hex.parse(), Ok(color));
        assert_eq!(serde_json::to_value(color)?, hex);
        assert_eq!(serde_json::from_value::<StatusColor>(hex.into())?, color);
        assert!(serde_json::from_value::<StatusColor>(name.into()).is_err());
    }
    for input in ["invalid", "#000000", "RED", " red", "#e30000", "#EA2C00"] {
        assert_eq!(
            input.parse::<StatusColor>(),
            Err(ParseColorError::new(
                input,
                "status",
                "red, coral, pink, light-purple, blue, green, light-green, orange, magenta, dark-gray"
            ))
        );
    }
    Ok(())
}

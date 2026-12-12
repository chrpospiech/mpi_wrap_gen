use super::*;
use crate::config::create_xlanguage;

fn bcast_call_info(name: &str) -> MpiCallInfo {
    let mut parameters = vec![
        "void* buffer".to_string(),
        "int count".to_string(),
        "MPI_Datatype datatype".to_string(),
        "int root".to_string(),
        "MPI_Comm comm".to_string(),
    ];
    if name == "Ibcast" {
        parameters.push("MPI_Request *request".to_string());
    }
    (name.to_string(), parameters)
}

#[test]
fn test_bcast_c() -> Result<()> {
    for name in ["Bcast", "Ibcast"] {
        let call_info = bcast_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::C, 0))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Count message_size = 0;\n",
                "if (root != MPI_PROC_NULL) {\n",
                "int datatype_size;\n",
                "PMPI_Type_size(datatype, &datatype_size);\n",
                "message_size =  (MPI_Count) count * datatype_size;\n",
                "        }"
            )
        );
    }
    Ok(())
}

#[test]
fn test_bcast_fortran() -> Result<()> {
    for name in ["Bcast", "Ibcast"] {
        let call_info = bcast_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::Fortran, 1))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Count message_size = 0;\n",
                "if (*root != MPI_PROC_NULL) {\n",
                "MPI_Fint datatype_size;\n",
                "MPI_Fint ierror_datatype_size;\n",
                "pmpi_type_size_(datatype, &datatype_size, &ierror_datatype_size);\n",
                "message_size =  (MPI_Count) *count * datatype_size;\n",
                "        }"
            )
        );
    }
    Ok(())
}

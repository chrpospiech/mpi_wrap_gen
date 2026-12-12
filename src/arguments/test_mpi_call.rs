use super::format_mpi_call;
use crate::config::{create_xlanguage, Languages};
use crate::mpi_calls::MpiCallInfo;
use anyhow::Result;

#[test]
fn format_mpi_call_c_formats_arguments() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype datatype".to_string(),
        ],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::C, 0))?;

    assert_eq!(formatted, "MPI_Send(buf, count, datatype)");
    Ok(())
}

#[test]
fn format_mpi_call_handles_c_complex_parameter_list() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Testall".to_string(),
        vec![
            "int count".to_string(),
            "MPI_Request array_of_requests[]".to_string(),
            "int *flag".to_string(),
            "MPI_Status array_of_statuses[]".to_string(),
        ],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::C, 0))?;

    assert_eq!(
        formatted,
        "MPI_Testall(count, array_of_requests, flag, array_of_statuses)"
    );
    Ok(())
}

#[test]
fn format_mpi_call_handles_multiple_pointers_and_array_dimensions() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Example".to_string(),
        vec!["int **values[2][ 3 ]".to_string(), "void".to_string()],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::C, 0))?;

    assert_eq!(formatted, "MPI_Example(values)");
    Ok(())
}

#[test]
fn format_mpi_call_rejects_missing_parameter_name() {
    let call_info: MpiCallInfo = ("Example".to_string(), vec!["  ".to_string()]);

    assert!(format_mpi_call(&call_info, &create_xlanguage(Languages::C, 0)).is_err());
}

#[test]
fn format_mpi_call_handles_empty_parameter_list_for_fortran() -> Result<()> {
    let call_info: MpiCallInfo = ("Barrier".to_string(), vec![]);

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::Fortran, 0))?;

    assert_eq!(formatted, "mpi_barrier(ierror)");
    Ok(())
}

#[test]
fn format_mpi_call_formats_fortran_arguments() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype datatype".to_string(),
            "char *name".to_string(),
        ],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::Fortran, 2))?;

    assert_eq!(
        formatted,
        format!(
            "mpi_send__({}, {})",
            "buf, count, datatype", "name, ierror, name_len"
        )
    );
    Ok(())
}

#[test]
fn format_mpi_call_normalizes_fortran_handle_arrays() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Waitsome".to_string(),
        vec![
            "MPI_Request array_of_requests[]".to_string(),
            "char *argv[]".to_string(),
        ],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::Fortran, 0))?;

    assert_eq!(
        formatted,
        "mpi_waitsome(array_of_requests, argv, ierror, argv_len)"
    );
    Ok(())
}

#[test]
fn format_mpi_call_fortran_handles_intent_in_arguments() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Comm_rank".to_string(),
        vec!["MPI_Comm comm".to_string(), "int *rank".to_string()],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::Fortran, 0))?;

    assert_eq!(formatted, "mpi_comm_rank(comm, rank, ierror)");
    Ok(())
}

#[test]
fn format_mpi_call_fortran_handles_aint_arguments() -> Result<()> {
    let call_info: MpiCallInfo = (
        "Get_address".to_string(),
        vec![
            "const void* location".to_string(),
            "MPI_Aint *address".to_string(),
        ],
    );

    let formatted = format_mpi_call(&call_info, &create_xlanguage(Languages::Fortran, 0))?;

    assert_eq!(formatted, "mpi_get_address(location, address, ierror)");
    Ok(())
}

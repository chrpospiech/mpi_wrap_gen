// Copyright 2026 mpi_wrap_gen C. Pospiech
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// File: macro_tests.rs
// Description: ~/tools/Rust/mpi_wrap_gen/src/mess_size/macro_tests.rs
// Author: Dr. Christoph Pospiech

use crate::config::{create_xlanguage, Languages};
use crate::macros::{comm_partners, mess_size, strip_type_info, var_name};
use crate::mpi_calls::MpiCallInfo;
use anyhow::Result;

#[test]
fn test_strip_type_info_macro() -> Result<()> {
    for (declaration, expected) in [
        ("int count", "count"),
        ("const void* buf", "buf"),
        ("char **argv", "argv"),
        ("const int counts[]", "counts"),
        ("int **values[2][ 3 ]", "values"),
    ] {
        assert_eq!(strip_type_info!(declaration)?, expected);
    }
    Ok(())
}

#[test]
fn test_strip_type_info_macro_missing_name() {
    for declaration in ["", "   ", "[2]", "*"] {
        let error = strip_type_info!(declaration).unwrap_err();
        assert!(error
            .to_string()
            .contains("failed to extract variable name"));
    }
}

#[test]
fn test_var_name_macro() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype datatype".to_string(),
            "const int counts[]".to_string(),
            "char **names[2][3]".to_string(),
        ],
    );
    let variable_name = var_name!(call_info, 1);
    assert_eq!(variable_name, "count");
    assert_eq!(var_name!(call_info, 3), "counts");
    assert_eq!(var_name!(call_info, 4), "names");
    Ok(())
}

#[test]
fn test_var_name_macro_with_xlanguage() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype datatype".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::Fortran, 0);
    let variable_name = var_name!(call_info, 1, xlanguage);
    assert_eq!(variable_name, "*count");
    Ok(())
}

#[test]
fn test_var_name_macro_out_of_bounds() {
    let call_info: MpiCallInfo = ("Send".to_string(), vec!["int count".to_string()]);
    let get_name = || -> Result<&str> { Ok(var_name!(call_info, 1)) };
    let error = get_name().unwrap_err().to_string();
    assert!(error.contains("argument index 1"));
    assert!(error.contains("Send"));
    assert!(error.contains("1 arguments"));

    let xlanguage = create_xlanguage(Languages::Fortran, 0);
    let get_fortran_name = || -> Result<String> { Ok(var_name!(call_info, 1, xlanguage)) };
    assert!(get_fortran_name()
        .unwrap_err()
        .to_string()
        .contains("argument index 1"));
}

#[test]
fn test_mess_size_macro_c() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype type".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::C, 0);
    let count_var = var_name!(call_info, 1);
    let datatype_var = var_name!(call_info, 2);
    let result: Result<String> = mess_size!(
        "MPI_Count message_size =",
        count_var,
        datatype_var,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    assert_eq!(
        result_str,
        "int type_size;\n\
        PMPI_Type_size(type, &type_size);\n\
        MPI_Count message_size = (MPI_Count) count * type_size;"
    );
    Ok(())
}

#[test]
fn test_mess_size_macro_f() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype type".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::Fortran, 1);
    let count_var = var_name!(call_info, 1);
    let datatype_var = var_name!(call_info, 2);
    let result: Result<String> = mess_size!(
        "MPI_Count message_size =",
        count_var,
        datatype_var,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    assert_eq!(
        result_str,
        "MPI_Fint type_size;\n\
        MPI_Fint ierror_type_size;\n\
        pmpi_type_size_(type, &type_size, &ierror_type_size);\n\
        MPI_Count message_size = (MPI_Count) *count * type_size;"
    );
    Ok(())
}

#[test]
fn test_mess_size_macro_ext_c() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Send".to_string(),
        vec![
            "const void* buf".to_string(),
            "int count".to_string(),
            "MPI_Datatype type".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::C, 0);
    let result: Result<String> = mess_size!(
        "MPI_Count message_size =",
        call_info,
        1, datatype_inx:2,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    assert_eq!(
        result_str,
        "int type_size;\n\
        PMPI_Type_size(type, &type_size);\n\
        MPI_Count message_size = (MPI_Count) count * type_size;"
    );
    Ok(())
}

#[test]
fn test_mess_size_macro_vec_c() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Scatterv".to_string(),
        vec![
            "const void* sendbuf".to_string(),
            "const int sendcounts[]".to_string(),
            "const int displs[]".to_string(),
            "MPI_Datatype sendtype".to_string(),
            "void* recvbuf".to_string(),
            "int recvcount".to_string(),
            "MPI_Datatype recvtype".to_string(),
            "int root".to_string(),
            "MPI_Comm comm".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::C, 0);
    let result: Result<String> = mess_size!(
        "MPI_Count message_size =",
        call_info,
        count_array_inx:1, datatype_inx:3,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    assert_eq!(
        result_str,
        "MPI_Count total_count = 0;\n\
         for (int i = 0; i < remote_size; i++) {\n\
            total_count += sendcounts[i];\n\
         }\n\
         if (!is_intercomm) {\n\
            total_count += sendcounts[remote_size];\n\
            total_count -= sendcounts[my_rank];\n\
         }\n\
        int sendtype_size;\n\
        PMPI_Type_size(sendtype, &sendtype_size);\n\
        MPI_Count message_size = (MPI_Count) total_count * sendtype_size;"
    );
    Ok(())
}

#[test]
fn test_mess_size_macro_w_c() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "All2allw".to_string(),
        vec![
            "const void* sendbuf".to_string(),
            "const int sendcounts[]".to_string(),
            "const int sdispls[]".to_string(),
            "const MPI_Datatype sendtypes[]".to_string(),
            "void* recvbuf".to_string(),
            "const int recvcounts[]".to_string(),
            "const int rdispls[]".to_string(),
            "const MPI_Datatype recvtypes[]".to_string(),
            "MPI_Comm comm".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::C, 0);
    let result: Result<String> = mess_size!(
        "MPI_Count message_size =",
        call_info,
        count_array_inx:1, datatype_array_inx:3,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    assert_eq!(
        result_str,
        "MPI_Count message_size = 0;\n\
        int sendtypes_size;\n\
         for (int i = 0; i < remote_size; i++) {\n\
            PMPI_Type_size(sendtypes[i], &sendtypes_size);\n\
            message_size += (MPI_Count) sendcounts[i] * sendtypes_size;\n\
         }\n\
         if (!is_intercomm) {\n\
            PMPI_Type_size(sendtypes[remote_size], &sendtypes_size);\n\
            message_size += (MPI_Count) sendcounts[remote_size] * sendtypes_size;\n\
            PMPI_Type_size(sendtypes[my_rank], &sendtypes_size);\n\
            message_size -= (MPI_Count) sendcounts[my_rank] * sendtypes_size;\n\
         }"
    );
    Ok(())
}

#[test]
fn test_mess_size_macro_w_f() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "All2allw".to_string(),
        vec![
            "const void* sendbuf".to_string(),
            "const int sendcounts[]".to_string(),
            "const int sdispls[]".to_string(),
            "const MPI_Datatype sendtypes[]".to_string(),
            "void* recvbuf".to_string(),
            "const int recvcounts[]".to_string(),
            "const int rdispls[]".to_string(),
            "const MPI_Datatype recvtypes[]".to_string(),
            "MPI_Comm comm".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::Fortran, 1);
    let result: Result<String> = mess_size!(
        "MPI_Count message_size =",
        call_info,
        count_array_inx:1, datatype_array_inx:3,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    assert_eq!(
        result_str,
        "MPI_Count message_size = 0;\n\
        MPI_Fint sendtypes_size;\n\
         for (int i = 0; i < remote_size; i++) {\n\
            {\n\
            MPI_Fint ierror_sendtypes_size;\n\
            pmpi_type_size_(sendtypes + i, &sendtypes_size, &ierror_sendtypes_size);\n\
            }\n\
            message_size += (MPI_Count) sendcounts[i] * sendtypes_size;\n\
         }\n\
         if (!is_intercomm) {\n\
            {\n\
            MPI_Fint ierror_sendtypes_size;\n\
            pmpi_type_size_(sendtypes + remote_size, &sendtypes_size, &ierror_sendtypes_size);\n\
            }\n\
            message_size += (MPI_Count) sendcounts[remote_size] * sendtypes_size;\n\
            {\n\
            MPI_Fint ierror_sendtypes_size;\n\
            pmpi_type_size_(sendtypes + my_rank, &sendtypes_size, &ierror_sendtypes_size);\n\
            }\n\
            message_size -= (MPI_Count) sendcounts[my_rank] * sendtypes_size;\n\
         }"
    );
    Ok(())
}

#[test]
fn test_comm_partners_macro_c() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Gather".to_string(),
        vec![
            "void* sendbuffer".to_string(),
            "int sendcount".to_string(),
            "MPI_Datatype sendtype".to_string(),
            "void* recvbuffer".to_string(),
            "int recvcount".to_string(),
            "MPI_Datatype recvtype".to_string(),
            "int root".to_string(),
            "MPI_Comm comm".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::C, 0);
    let result: Result<String> = comm_partners!(
        call_info,
        root_inx: 6,
        comm_inx: 7,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    let expected_str = "int remote_size = 0;\n\
        int my_rank = 0;\n\
        int is_root = 0;\n\
        int is_intercomm;\n\
        PMPI_Comm_test_inter(comm, &is_intercomm);\n\
        if (is_intercomm) {\n\
        if (root == MPI_ROOT) {\n\
        PMPI_Comm_remote_size(comm, &remote_size);\n\
        is_root = 1;\n\
        } else if (root != MPI_PROC_NULL) {\n\
        remote_size = 1;\n\
        }\n\
        // End of inter-communicator code\n\
        } else {\n\
        // Intra-communicator code\n\
        PMPI_Comm_rank(comm, &my_rank);\n\
        if (my_rank == root) {\n\
        PMPI_Comm_size(comm, &remote_size);\n\
        remote_size -= 1;\n\
        is_root = 1;\n\
        } else {\n\
        remote_size = 1;\n\
        }\n\
        }\n\
        // End of intra-communicator code";
    assert_eq!(result_str, expected_str);
    Ok(())
}

#[test]
fn test_comm_partners_macro_f() -> Result<()> {
    let call_info: &MpiCallInfo = &(
        "Gather".to_string(),
        vec![
            "void* sendbuffer".to_string(),
            "int sendcount".to_string(),
            "MPI_Datatype sendtype".to_string(),
            "void* recvbuffer".to_string(),
            "int recvcount".to_string(),
            "MPI_Datatype recvtype".to_string(),
            "int root".to_string(),
            "MPI_Comm comm".to_string(),
        ],
    );
    let xlanguage = create_xlanguage(Languages::Fortran, 1);
    let result: Result<String> = comm_partners!(
        call_info,
        root_inx: 6,
        comm_inx: 7,
        xlanguage
    );
    assert!(result.is_ok());
    let result_str = &result.unwrap();
    let expected_str = "MPI_Fint remote_size = 0;\n\
        MPI_Fint my_rank = 0;\n\
        MPI_Fint is_root = 0;\n\
        MPI_Fint is_intercomm;\n\
        MPI_Fint ierror_is_intercomm;\n\
        pmpi_comm_test_inter_(comm, &is_intercomm, &ierror_is_intercomm);\n\
        if (is_intercomm) {\n\
        if (*root == MPI_ROOT) {\n\
        MPI_Fint ierror_remote_size;\n\
        pmpi_comm_remote_size_(comm, &remote_size, &ierror_remote_size);\n\
        is_root = 1;\n\
        } else if (*root != MPI_PROC_NULL) {\n\
        remote_size = 1;\n\
        }\n\
        // End of inter-communicator code\n\
        } else {\n\
        // Intra-communicator code\n\
        MPI_Fint ierror_my_rank;\n\
        pmpi_comm_rank_(comm, &my_rank, &ierror_my_rank);\n\
        if (my_rank == *root) {\n\
        MPI_Fint ierror_remote_size;\n\
        pmpi_comm_size_(comm, &remote_size, &ierror_remote_size);\n\
        remote_size -= 1;\n\
        is_root = 1;\n\
        } else {\n\
        remote_size = 1;\n\
        }\n\
        }\n\
        // End of intra-communicator code";
    assert_eq!(result_str, expected_str);
    Ok(())
}

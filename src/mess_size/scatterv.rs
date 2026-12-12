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
// File: scatterv.rs
// Description: ~/tools/Rust/mpi_wrap_gen/src/mess_size/scatterv.rs
// Author: Dr. Christoph Pospiech

use super::*;
use crate::config::create_xlanguage;

fn scatterv_call_info() -> MpiCallInfo {
    (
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
    )
}

#[test]
fn test_scatterv_c() -> Result<()> {
    let call_info = scatterv_call_info();
    let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::C, 0))?;
    assert_eq!(
        code,
        "int remote_size = 0;\n\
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
        // End of intra-communicator code\n\
        MPI_Count message_size = 0;\n\
        if (is_root) {\n\
        MPI_Count total_count = 0;\n\
        for (int i = 0; i < remote_size; i++) {\n\
            total_count += sendcounts[i];\n\
        }\n\
        if (!is_intercomm) {\n\
            total_count += sendcounts[remote_size];\n\
            total_count -= sendcounts[my_rank];\n\
        }\n\
        int sendtype_size;\n\
        PMPI_Type_size(sendtype, &sendtype_size);\n\
        message_size = (MPI_Count) total_count * sendtype_size;\n\
        } else if (remote_size > 0) {\n\
        int recvtype_size;\n\
        PMPI_Type_size(recvtype, &recvtype_size);\n\
        message_size = remote_size * (MPI_Count) recvcount * recvtype_size;\n\
        }"
    );
    Ok(())
}

#[test]
fn test_scatterv_fortran() -> Result<()> {
    let call_info = scatterv_call_info();
    let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::Fortran, 1))?;
    assert_eq!(
        code,
        "MPI_Fint remote_size = 0;\n\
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
        // End of intra-communicator code\n\
        MPI_Count message_size = 0;\n\
        if (is_root) {\n\
        MPI_Count total_count = 0;\n\
        for (int i = 0; i < remote_size; i++) {\n\
            total_count += sendcounts[i];\n\
        }\n\
        if (!is_intercomm) {\n\
            total_count += sendcounts[remote_size];\n\
            total_count -= sendcounts[my_rank];\n\
        }\n\
        MPI_Fint sendtype_size;\n\
        MPI_Fint ierror_sendtype_size;\n\
        pmpi_type_size_(sendtype, &sendtype_size, &ierror_sendtype_size);\n\
        message_size = (MPI_Count) total_count * sendtype_size;\n\
        } else if (remote_size > 0) {\n\
        MPI_Fint recvtype_size;\n\
        MPI_Fint ierror_recvtype_size;\n\
        pmpi_type_size_(recvtype, &recvtype_size, &ierror_recvtype_size);\n\
        message_size = remote_size * (MPI_Count) *recvcount * recvtype_size;\n\
        }"
    );
    Ok(())
}
